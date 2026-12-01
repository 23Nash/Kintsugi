import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { HealthCard } from "./HealthCard";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, health: vi.fn() };
});

const health = vi.mocked(api.health);

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

describe("HealthCard", () => {
  it("shows the number of applied migrations", async () => {
    health.mockResolvedValue({ appliedMigrations: 1 });

    render(<HealthCard />);

    expect((await screen.findByRole("status")).textContent).toBe(
      "Database healthy: 1 applied migration",
    );
  });

  it("disables Check again while loading and enables it after", async () => {
    health.mockResolvedValue({ appliedMigrations: 2 });

    render(<HealthCard />);

    const button = screen.getByRole("button", { name: "Check again" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText("Checking database…")).toBeTruthy();
    await screen.findByRole("status");
    expect((button as HTMLButtonElement).disabled).toBe(false);
  });

  it("shows the error when the health command fails", async () => {
    health.mockRejectedValue({
      kind: "databaseUnavailable",
      message: "cannot open kintsugi.db",
    });

    render(<HealthCard />);

    expect((await screen.findByRole("alert")).textContent).toBe(
      "Database error: cannot open kintsugi.db",
    );
  });
});
