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
  return {
    ...actual,
    todayQueue: vi.fn(),
    recordAction: vi.fn(),
    openProblemPage: vi.fn(),
  };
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
  topics: [],
};

function queue(partial: Partial<api.TodayQueue>): api.TodayQueue {
  return {
    items: [],
    more: 0,
    doneToday: 0,
    dailyCap: 3,
    suggestions: [],
    catalogueFetchedAt: "2026-12-02T08:00:00.000Z",
    ...partial,
  };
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

  describe("keyboard", () => {
    const second = { ...problem, id: 10, name: "Second One" };

    async function ready() {
      vi.mocked(api.todayQueue).mockResolvedValue(
        queue({ items: [problem, second] }),
      );
      vi.mocked(api.recordAction).mockResolvedValue();
      render(<TodayPage dataVersion={0} />);
      await screen.findByRole("list", { name: "Reviews" });
    }

    it("marks the first item selected and moves with J and K", async () => {
      await ready();
      const rows = screen.getAllByRole("listitem");
      expect(rows[0]?.getAttribute("aria-current")).toBe("true");
      fireEvent.keyDown(window, { key: "j" });
      await waitFor(() =>
        expect(rows[1]?.getAttribute("aria-current")).toBe("true"),
      );
      expect(rows[0]?.getAttribute("aria-current")).toBeNull();
      fireEvent.keyDown(window, { key: "k" });
      await waitFor(() =>
        expect(rows[0]?.getAttribute("aria-current")).toBe("true"),
      );
    });

    it("acts on the selected item and announces it", async () => {
      await ready();
      fireEvent.keyDown(window, { key: "j" });
      fireEvent.keyDown(window, { key: "2" });
      await waitFor(() =>
        expect(api.recordAction).toHaveBeenCalledWith(10, "failed"),
      );
      await waitFor(() =>
        expect(screen.getByRole("status").textContent).toBe(
          "Marked Second One failed; it comes back in 3 days",
        ),
      );
    });

    it("ignores keys from fields, dialogs, handled events and Shift", async () => {
      await ready();
      const input = document.createElement("input");
      const dialog = document.createElement("div");
      dialog.setAttribute("role", "dialog");
      const inside = document.createElement("button");
      dialog.appendChild(inside);
      document.body.append(input, dialog);
      fireEvent.keyDown(input, { key: "1" });
      fireEvent.keyDown(inside, { key: "1" });
      fireEvent.keyDown(window, { key: "1", shiftKey: true });
      const handled = new KeyboardEvent("keydown", {
        key: "1",
        cancelable: true,
      });
      handled.preventDefault();
      window.dispatchEvent(handled);
      input.remove();
      dialog.remove();
      expect(api.recordAction).not.toHaveBeenCalled();
    });

    it("ignores action keys while an action runs", async () => {
      await ready();
      vi.mocked(api.recordAction).mockReturnValue(new Promise(() => {}));
      fireEvent.keyDown(window, { key: "1" });
      fireEvent.keyDown(window, { key: "3" });
      await waitFor(() => expect(api.recordAction).toHaveBeenCalledTimes(1));
      expect(api.recordAction).toHaveBeenCalledWith(9, "solved");
    });

    it("shows each button's key", async () => {
      await ready();
      expect(document.querySelectorAll("kbd").length).toBe(8);
    });
  });

  describe("suggestions", () => {
    const suggestion: api.Suggestion = {
      judge: "codeforces",
      externalId: "4/A",
      name: "Watermelon",
      rating: 800,
      solvedCount: 1234567,
      url: "https://codeforces.com/problemset/problem/4/A",
      started: false,
    };

    it("shows name, rating and solved count, and marks a started one", async () => {
      vi.mocked(api.todayQueue).mockResolvedValue(
        queue({
          suggestions: [
            suggestion,
            {
              ...suggestion,
              externalId: "71/A",
              name: "Way Too Long",
              started: true,
            },
          ],
        }),
      );

      render(<TodayPage dataVersion={0} />);

      const list = await screen.findByRole("list", { name: "Suggestions" });
      const [first, second] = within(list).getAllByRole("listitem");
      expect(first.textContent).toContain("Watermelon");
      expect(first.textContent).toContain("800");
      expect(first.textContent).toContain("Solved by 1,234,567");
      expect(within(first).queryByText("Started")).toBeNull();
      expect(within(second).getByText("Started")).toBeTruthy();
    });

    it("Start opens the problem page", async () => {
      vi.mocked(api.todayQueue).mockResolvedValue(
        queue({ suggestions: [suggestion] }),
      );
      vi.mocked(api.openProblemPage).mockResolvedValue(undefined);
      render(<TodayPage dataVersion={0} />);

      fireEvent.click(
        await screen.findByRole("button", { name: "Start Watermelon" }),
      );

      await waitFor(() =>
        expect(api.openProblemPage).toHaveBeenCalledWith("codeforces", "4/A"),
      );
    });

    it("says suggestions appear after the next sync before the first fetch", async () => {
      vi.mocked(api.todayQueue).mockResolvedValue(
        queue({ catalogueFetchedAt: null }),
      );

      render(<TodayPage dataVersion={0} />);

      expect(
        await screen.findByText("Suggestions appear after the next sync"),
      ).toBeTruthy();
    });

    it("keeps suggestions out of the J/K selection", async () => {
      vi.mocked(api.todayQueue).mockResolvedValue(
        queue({ items: [problem], suggestions: [suggestion] }),
      );
      render(<TodayPage dataVersion={0} />);
      await screen.findByRole("list", { name: "Suggestions" });

      fireEvent.keyDown(window, { key: "j" });

      const reviews = screen.getByRole("list", { name: "Reviews" });
      expect(within(reviews).getAllByRole("listitem")).toHaveLength(1);
      expect(
        screen
          .getByRole("list", { name: "Suggestions" })
          .querySelector("[aria-current]"),
      ).toBeNull();
    });
  });
});
