import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { TodayPage } from "./TodayPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, todayQueue: vi.fn(), recordAction: vi.fn() };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

const problem: api.ProblemSummary = {
  id: 9,
  judge: "codeforces",
  externalId: "1950/C",
  name: "Clock Conversion",
  url: "https://codeforces.com/contest/1950/problem/C",
  rating: 800,
  status: "broken",
  everRepaired: false,
  submissions: 2,
  lastSubmittedAt: null,
  dueAt: "2020-01-01T00:00:00.000Z",
  reviewStep: 1,
};

function queue(partial: Partial<api.TodayQueue>): api.TodayQueue {
  return { items: [], more: 0, doneToday: 0, dailyCap: 3, ...partial };
}

describe("TodayPage", () => {
  it("lists today's reviews with their step and due date", async () => {
    vi.mocked(api.todayQueue).mockResolvedValue(queue({ items: [problem] }));

    render(<TodayPage dataVersion={0} />);

    const list = await screen.findByRole("list", { name: "Reviews" });
    expect(within(list).getByRole("heading").textContent).toBe(
      "Clock Conversion",
    );
    expect(list.textContent).toMatch(/Review 1 of 4 · Overdue by \d+ days/);
    expect(screen.getByText("0 of 3 reviews done today")).toBeTruthy();
  });

  it("records an action, announces it and reloads the queue", async () => {
    vi.mocked(api.todayQueue)
      .mockResolvedValueOnce(queue({ items: [problem] }))
      .mockResolvedValueOnce(queue({ doneToday: 1 }));
    vi.mocked(api.recordAction).mockResolvedValue();

    render(<TodayPage dataVersion={0} />);
    const group = await screen.findByRole("group", {
      name: "Review Clock Conversion",
    });
    fireEvent.click(within(group).getByRole("button", { name: "Solved" }));

    expect(await screen.findByText("Nothing to review today")).toBeTruthy();
    expect(api.recordAction).toHaveBeenCalledWith(9, "solved");
    expect(screen.getByRole("status").textContent).toBe(
      "Marked Clock Conversion solved",
    );
    expect(screen.getByText("1 of 3 reviews done today")).toBeTruthy();
  });

  it("disables the buttons while an action runs", async () => {
    vi.mocked(api.todayQueue).mockResolvedValue(queue({ items: [problem] }));
    vi.mocked(api.recordAction).mockReturnValue(new Promise(() => {}));

    render(<TodayPage dataVersion={0} />);
    const group = await screen.findByRole("group", {
      name: "Review Clock Conversion",
    });
    fireEvent.click(within(group).getByRole("button", { name: "Snooze" }));

    await waitFor(() =>
      expect(
        (
          within(group).getByRole("button", {
            name: "Skip",
          }) as HTMLButtonElement
        ).disabled,
      ).toBe(true),
    );
  });

  it("says when the cap is reached", async () => {
    vi.mocked(api.todayQueue).mockResolvedValue(
      queue({ doneToday: 3, more: 2 }),
    );
    render(<TodayPage dataVersion={0} />);
    expect(
      await screen.findByText("You've reached today's cap. 2 more are due."),
    ).toBeTruthy();
  });

  it("shows an action error and keeps the queue", async () => {
    vi.mocked(api.todayQueue).mockResolvedValue(queue({ items: [problem] }));
    vi.mocked(api.recordAction).mockRejectedValue({
      kind: "notFound",
      message: "not found",
    });

    render(<TodayPage dataVersion={0} />);
    const group = await screen.findByRole("group", {
      name: "Review Clock Conversion",
    });
    fireEvent.click(within(group).getByRole("button", { name: "Skip" }));

    expect((await screen.findByRole("alert")).textContent).toBe("not found");
    expect(screen.getByRole("list", { name: "Reviews" })).toBeTruthy();
  });
});
