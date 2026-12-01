import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { ProblemDetailPage } from "./ProblemDetailPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, getProblem: vi.fn(), recordAction: vi.fn() };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function summary(partial: Partial<api.ProblemSummary>): api.ProblemSummary {
  return {
    id: 7,
    judge: "codeforces",
    externalId: "1950/C",
    name: "Clock Conversion",
    url: null,
    rating: 800,
    status: "broken",
    everRepaired: false,
    submissions: 2,
    lastSubmittedAt: null,
    dueAt: null,
    reviewStep: null,
    ...partial,
  };
}

function submission(partial: Partial<api.SubmissionRow>): api.SubmissionRow {
  return {
    id: 1,
    verdict: "wrong",
    rawVerdict: "WRONG_ANSWER",
    language: "C++20",
    submittedAt: "2026-11-01T10:00:00.000Z",
    timeMs: null,
    memoryBytes: null,
    ...partial,
  };
}

function open(onBack = () => {}) {
  render(<ProblemDetailPage problemId={7} dataVersion={0} onBack={onBack} />);
}

describe("ProblemDetailPage", () => {
  it("renders the problem, its status, next review and submissions", async () => {
    vi.mocked(api.getProblem).mockResolvedValue({
      problem: summary({
        status: "broken",
        everRepaired: true,
        dueAt: "2999-01-01T00:00:00.000Z",
        reviewStep: 2,
      }),
      submissions: [
        submission({ id: 3, verdict: "accepted", language: "Rust" }),
        submission({ id: 2, verdict: "other", rawVerdict: "SKIPPED" }),
        submission({ id: 1, verdict: "time", language: null }),
      ],
    });
    open();

    expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe(
      "Clock Conversion",
    );
    expect(screen.getByText("1950/C")).toBeTruthy();
    expect(screen.getByText("Broken")).toBeTruthy();
    expect(screen.getByText("Repaired before")).toBeTruthy();
    expect(screen.getByText(/Next review: Due in/)).toBeTruthy();
    expect(screen.getByText(/Review 2 of 4/)).toBeTruthy();
    expect(screen.getByText("Accepted")).toBeTruthy();
    expect(screen.getByText("Time limit")).toBeTruthy();
    expect(screen.getByText("SKIPPED")).toBeTruthy();
    expect(screen.getByText("Rust")).toBeTruthy();
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows[0].textContent).toContain("Accepted");
    expect(rows[2].textContent).toContain("Time limit");
  });

  it("skips a problem and refreshes the detail", async () => {
    vi.mocked(api.getProblem)
      .mockResolvedValueOnce({ problem: summary({}), submissions: [] })
      .mockResolvedValueOnce({
        problem: summary({ status: "retired" }),
        submissions: [],
      });
    vi.mocked(api.recordAction).mockResolvedValue(undefined);
    open();

    fireEvent.click(await screen.findByRole("button", { name: "Skip" }));

    expect(await screen.findByText("Retired")).toBeTruthy();
    expect(api.recordAction).toHaveBeenCalledWith(7, "skip");
    expect(api.getProblem).toHaveBeenCalledTimes(2);
  });

  it("keeps the detail and shows the error when an action fails", async () => {
    vi.mocked(api.getProblem).mockResolvedValue({
      problem: summary({}),
      submissions: [],
    });
    vi.mocked(api.recordAction).mockRejectedValue({
      kind: "database",
      message: "locked",
    });
    open();

    fireEvent.click(await screen.findByRole("button", { name: "Skip" }));

    expect((await screen.findByRole("alert")).textContent).toBe("locked");
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
      "Clock Conversion",
    );
    expect(screen.queryByText(/Could not load problem/)).toBeNull();
  });

  it("shows run time and memory for each submission", async () => {
    vi.mocked(api.getProblem).mockResolvedValue({
      problem: summary({}),
      submissions: [
        submission({ id: 2, timeMs: 46, memoryBytes: 3 * 1024 * 1024 }),
        submission({ id: 1 }),
      ],
    });
    open();

    expect(await screen.findByText("46 ms")).toBeTruthy();
    expect(screen.getByText("3.0 MB")).toBeTruthy();
  });

  it("unskips a retired problem", async () => {
    vi.mocked(api.getProblem)
      .mockResolvedValueOnce({
        problem: summary({ status: "retired" }),
        submissions: [],
      })
      .mockResolvedValueOnce({ problem: summary({}), submissions: [] });
    vi.mocked(api.recordAction).mockResolvedValue(undefined);
    open();

    expect(screen.queryByRole("button", { name: "Skip" })).toBeNull();
    fireEvent.click(await screen.findByRole("button", { name: "Unskip" }));

    expect(await screen.findByText("Broken")).toBeTruthy();
    expect(api.recordAction).toHaveBeenCalledWith(7, "unskip");
  });

  it("shows not found for a missing problem", async () => {
    vi.mocked(api.getProblem).mockRejectedValue({
      kind: "notFound",
      message: "not found",
    });
    open();

    expect(await screen.findByText("Problem not found")).toBeTruthy();
  });

  it("calls onBack", async () => {
    vi.mocked(api.getProblem).mockResolvedValue({
      problem: summary({}),
      submissions: [],
    });
    const onBack = vi.fn();
    open(onBack);
    await screen.findByRole("heading", { level: 1 });

    fireEvent.click(screen.getByRole("button", { name: "Back to Problems" }));

    expect(onBack).toHaveBeenCalledOnce();
  });
});
