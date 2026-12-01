import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { ProblemsPage } from "./ProblemsPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, listProblems: vi.fn() };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function problem(partial: Partial<api.ProblemSummary>): api.ProblemSummary {
  return {
    id: 1,
    judge: "codeforces",
    externalId: "1950/C",
    name: "Clock Conversion",
    url: null,
    rating: 800,
    status: "solved",
    everRepaired: false,
    submissions: 1,
    lastSubmittedAt: null,
    dueAt: null,
    reviewStep: null,
    ...partial,
  };
}

describe("ProblemsPage", () => {
  it("lists problems with their status and a summary", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([
      problem({ id: 1, status: "broken", dueAt: "2020-01-01T00:00:00.000Z" }),
      problem({
        id: 2,
        externalId: "1950/D",
        name: "Product of Binary Decimals",
        status: "repaired",
        everRepaired: true,
      }),
    ]);

    render(<ProblemsPage dataVersion={0} />);

    const table = await screen.findByRole("table", { name: "Problems" });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(3);
    expect(rows[1].textContent).toContain("Clock Conversion1950/C");
    expect(rows[1].textContent).toContain("Broken");
    expect(rows[1].textContent).toMatch(/Overdue by \d+ days/);
    expect(rows[2].textContent).toContain("Repaired");
    expect(screen.getByText("2 problems · 1 broken · 1 repaired")).toBeTruthy();
  });

  it("points to Settings when there are no problems", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([]);
    render(<ProblemsPage dataVersion={0} />);
    expect(await screen.findByText("No problems yet")).toBeTruthy();
  });

  it("shows a load error", async () => {
    vi.mocked(api.listProblems).mockRejectedValue({
      kind: "database",
      message: "locked",
    });
    render(<ProblemsPage dataVersion={0} />);
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Could not load problems: locked",
    );
  });

  it("reloads when the data version changes", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([]);
    const { rerender } = render(<ProblemsPage dataVersion={0} />);
    await screen.findByText("No problems yet");
    vi.mocked(api.listProblems).mockResolvedValue([problem({})]);

    rerender(<ProblemsPage dataVersion={1} />);

    expect(await screen.findByRole("table", { name: "Problems" })).toBeTruthy();
    expect(api.listProblems).toHaveBeenCalledTimes(2);
  });
});
