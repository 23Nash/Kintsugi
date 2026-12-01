import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { SettingsPage } from "./SettingsPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    listAccounts: vi.fn(),
    addAccount: vi.fn(),
    removeAccount: vi.fn(),
    health: vi.fn(),
  };
});

const tourist: api.Account = {
  id: 1,
  judge: "codeforces",
  handle: "tourist",
  createdAt: "2026-11-30T00:00:00.000Z",
  lastSuccessAt: null,
  lastError: null,
};

beforeEach(() => {
  vi.mocked(api.health).mockResolvedValue({ appliedMigrations: 7 });
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

describe("SettingsPage", () => {
  it("lists handles and shows the database health under About", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    const list = await screen.findByRole("list", { name: "Handles" });
    expect(list.textContent).toContain("tourist");
    expect(list.textContent).toContain("Not synced yet");
    expect((await screen.findByRole("status")).textContent).toBe(
      "Database healthy: 7 applied migrations",
    );
  });

  it("adds a handle and asks for a sync", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.addAccount).mockResolvedValue(tourist);
    const onAccountAdded = vi.fn();

    render(<SettingsPage onAccountAdded={onAccountAdded} dataVersion={0} />);
    const input = await screen.findByLabelText("Codeforces handle");
    fireEvent.change(input, { target: { value: " TOURIST " } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await screen.findByRole("list", { name: "Handles" });
    expect(api.addAccount).toHaveBeenCalledWith("TOURIST");
    expect(onAccountAdded).toHaveBeenCalledOnce();
    expect((input as HTMLInputElement).value).toBe("");
  });

  it("shows a bad handle on the input", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.addAccount).mockRejectedValue({
      kind: "validation",
      message: 'Codeforces has no user "zz"',
      field: "handle",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = await screen.findByLabelText("Codeforces handle");
    fireEvent.change(input, { target: { value: "zz" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    expect(await screen.findByText('Codeforces has no user "zz"')).toBeTruthy();
    expect(input.getAttribute("aria-invalid")).toBe("true");
  });

  it("removes a handle", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.removeAccount).mockResolvedValue();

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Remove tourist" }),
    );

    await waitFor(() =>
      expect(screen.queryByRole("list", { name: "Handles" })).toBeNull(),
    );
    expect(api.removeAccount).toHaveBeenCalledWith(1);
  });

  it("reloads handles when a sync finishes", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    const { rerender } = render(
      <SettingsPage onAccountAdded={() => {}} dataVersion={0} />,
    );
    await screen.findByRole("list", { name: "Handles" });

    vi.mocked(api.listAccounts).mockResolvedValue([
      { ...tourist, lastSuccessAt: new Date().toISOString() },
    ]);
    rerender(<SettingsPage onAccountAdded={() => {}} dataVersion={1} />);

    expect(await screen.findByText("Synced just now")).toBeTruthy();
  });
});
