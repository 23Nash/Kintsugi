import { StrictMode } from "react";
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { AppShell } from "./AppShell";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    syncStatus: vi.fn(),
    startSync: vi.fn(),
    onSyncStatus: vi.fn(),
    todayQueue: vi.fn(),
    listProblems: vi.fn(),
    getProblem: vi.fn(),
    getTopicReport: vi.fn(),
    listAccounts: vi.fn(),
    health: vi.fn(),
    listFolders: vi.fn(),
    practiceStatus: vi.fn(),
    onPracticeReceived: vi.fn(),
    onPracticeRejected: vi.fn(),
  };
});

beforeEach(() => {
  vi.mocked(api.getTopicReport).mockRejectedValue({
    kind: "unknown",
    message: "no report in this test",
  });
  vi.mocked(api.onSyncStatus).mockResolvedValue(() => {});
  vi.mocked(api.syncStatus).mockResolvedValue({
    seq: 1,
    running: false,
    fetched: 0,
    inserted: 0,
    lastFinishedAt: null,
    errors: [],
    warnings: [],
  });
  vi.mocked(api.todayQueue).mockResolvedValue({
    items: [],
    more: 0,
    doneToday: 0,
    dailyCap: 3,
    suggestions: [],
    catalogueFetchedAt: null,
  });
  vi.mocked(api.listProblems).mockResolvedValue([]);
  vi.mocked(api.listAccounts).mockResolvedValue([]);
  vi.mocked(api.health).mockResolvedValue({ appliedMigrations: 7 });
  vi.mocked(api.onPracticeReceived).mockResolvedValue(() => {});
  vi.mocked(api.onPracticeRejected).mockResolvedValue(() => {});
  vi.mocked(api.listFolders).mockResolvedValue([]);
  vi.mocked(api.practiceStatus).mockResolvedValue({
    listener: { state: "listening", port: 1327 },
    solutionsRoot: "C:\\Solutions",
    zed: { found: true, path: "C:\\Zed\\zed.exe" },
    jdk: { found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" },
  });
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

describe("AppShell", () => {
  it("opens on Today and switches sections from the sidebar", async () => {
    render(<AppShell />);
    expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe(
      "Today",
    );
    const nav = screen.getByRole("navigation", { name: "Sections" });
    expect(
      screen
        .getByRole("button", { name: "Today" })
        .getAttribute("aria-current"),
    ).toBe("page");

    fireEvent.click(screen.getByRole("button", { name: "Problems" }));
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
      "Problems",
    );

    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
      "Settings",
    );
    expect(nav.textContent).toContain("Not synced yet");
  });

  it("orders the sidebar Today, Practice, Problems, Topics, Settings", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue({
      level: 1200,
      levelSource: "inferred",
      inferredLevel: 1200,
      topics: [],
      bands: [],
      comfortCeiling: null,
      practiceNext: [],
      leftOut: { unrated: 0, notInCatalogue: 0, otherJudge: 0 },
      unmappedTags: 0,
      catalogueFetchedAt: null,
    });
    render(<AppShell />);
    await screen.findByRole("heading", { level: 1 });
    const nav = screen.getByRole("navigation", { name: "Sections" });
    const labels = within(nav)
      .getAllByRole("button")
      .map((button) => button.textContent)
      .filter((text) =>
        ["Today", "Practice", "Problems", "Topics", "Settings"].includes(
          text ?? "",
        ),
      );
    expect(labels).toEqual([
      "Today",
      "Practice",
      "Problems",
      "Topics",
      "Settings",
    ]);

    fireEvent.click(screen.getByRole("button", { name: "Topics" }));
    expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe(
      "Topics",
    );
  });

  it("lists Practice after Today in the sidebar", async () => {
    render(<AppShell />);
    await screen.findByRole("heading", { level: 1 });
    const labels = screen
      .getAllByRole("button")
      .map((button) => button.textContent)
      .filter((text) => ["Today", "Practice", "Problems"].includes(text ?? ""));
    expect(labels).toEqual(["Today", "Practice", "Problems"]);

    fireEvent.click(screen.getByRole("button", { name: "Practice" }));
    expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe(
      "Practice",
    );
  });

  it("brings Practice forward when a problem arrives, and shows it selected", async () => {
    let received: (folder: api.Folder) => void = () => {};
    vi.mocked(api.onPracticeReceived).mockImplementation((handler) => {
      received = handler;
      return Promise.resolve(() => {});
    });
    render(<AppShell />);
    await screen.findByRole("heading", { level: 1, name: "Today" });
    await waitFor(() => expect(api.onPracticeReceived).toHaveBeenCalled());

    const folder: api.Folder = {
      id: 4,
      judge: "codeforces",
      externalId: "954/G",
      name: "G. Castle Defense",
      url: "https://codeforces.com/problemset/problem/954/G",
      path: "C:\\Solutions\\codeforces\\954G",
      sourceFile: "Main.java",
      timeLimitMs: 1500,
      memoryLimitMb: 256,
      interactive: false,
      inputKind: "stdin",
      outputKind: "stdout",
      runsOffReason: null,
      createdAt: "2026-12-02T10:00:00.000Z",
    };
    vi.mocked(api.listFolders).mockResolvedValue([folder]);
    act(() => received(folder));

    expect(
      (await screen.findByRole("heading", { level: 2, name: folder.name }))
        .textContent,
    ).toBe("G. Castle Defense");
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
      "Practice",
    );
  });

  it("starts a sync from the sidebar", async () => {
    vi.mocked(api.startSync).mockResolvedValue({ alreadyRunning: false });
    render(<AppShell />);
    await screen.findByText("Not synced yet");

    fireEvent.click(screen.getByRole("button", { name: "Sync now" }));

    expect(await screen.findByText("Starting sync…")).toBeTruthy();
    expect(api.startSync).toHaveBeenCalledOnce();
  });

  it("keeps the Problems filter when leaving and returning", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([
      {
        id: 1,
        judge: "codeforces",
        externalId: "1/A",
        name: "Alpha",
        url: null,
        rating: null,
        status: "broken",
        everRepaired: false,
        submissions: 1,
        lastSubmittedAt: null,
        dueAt: null,
        reviewStep: null,
        topics: [],
      },
    ]);
    render(<AppShell />);
    fireEvent.click(await screen.findByRole("button", { name: "Problems" }));
    fireEvent.change(await screen.findByLabelText("Search"), {
      target: { value: "alp" },
    });
    fireEvent.change(screen.getByLabelText("Status"), {
      target: { value: "broken" },
    });

    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    fireEvent.click(screen.getByRole("button", { name: "Problems" }));

    expect(
      (await screen.findByLabelText<HTMLInputElement>("Search")).value,
    ).toBe("alp");
    expect(screen.getByLabelText<HTMLSelectElement>("Status").value).toBe(
      "broken",
    );
  });

  it("opens a problem and Back keeps the Problems filter", async () => {
    const summary: api.ProblemSummary = {
      id: 1,
      judge: "codeforces",
      externalId: "1/A",
      name: "Alpha",
      url: null,
      rating: null,
      status: "broken",
      everRepaired: false,
      submissions: 1,
      lastSubmittedAt: null,
      dueAt: null,
      reviewStep: null,
      topics: [],
    };
    vi.mocked(api.listProblems).mockResolvedValue([summary]);
    vi.mocked(api.getProblem).mockResolvedValue({
      problem: summary,
      submissions: [],
      actions: [],
      folder: null,
    });
    render(<AppShell />);
    fireEvent.click(await screen.findByRole("button", { name: "Problems" }));
    fireEvent.change(await screen.findByLabelText("Search"), {
      target: { value: "alp" },
    });

    fireEvent.click(screen.getByRole("button", { name: "Alpha" }));
    expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe(
      "Alpha",
    );
    expect(api.getProblem).toHaveBeenCalledWith(1);

    fireEvent.click(screen.getByRole("button", { name: "Back to Problems" }));
    expect(
      (await screen.findByLabelText<HTMLInputElement>("Search")).value,
    ).toBe("alp");
  });

  const account = (lastSuccessAt: string | null) => ({
    id: 1,
    judge: "codeforces",
    handle: "tourist",
    createdAt: "2026-01-01T00:00:00Z",
    lastSuccessAt,
    lastError: null,
  });

  it("syncs once on launch when an account is stale", async () => {
    vi.mocked(api.startSync).mockResolvedValue({ alreadyRunning: false });
    vi.mocked(api.listAccounts).mockResolvedValue([
      account(new Date(Date.now() - 16 * 60_000).toISOString()),
    ]);
    render(
      <StrictMode>
        <AppShell />
      </StrictMode>,
    );
    expect(await screen.findByText("Starting sync…")).toBeTruthy();
    await waitFor(() => expect(api.startSync).toHaveBeenCalledOnce());
  });

  it("does not sync on launch when the data is fresh", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([
      account(new Date(Date.now() - 60_000).toISOString()),
    ]);
    render(
      <StrictMode>
        <AppShell />
      </StrictMode>,
    );
    await waitFor(() => expect(api.listAccounts).toHaveBeenCalled());
    await screen.findByRole("heading", { level: 1 });
    expect(api.startSync).not.toHaveBeenCalled();
  });

  it("opens Problems filtered by the topic of the clicked Topics row", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue({
      level: 1200,
      levelSource: "inferred",
      inferredLevel: 1200,
      topics: [
        {
          topic: "dp",
          level: 1300,
          se: 100,
          n: 5,
          nEff: 4,
          gap: 100,
          weak: false,
          enoughData: true,
        },
      ],
      bands: [],
      comfortCeiling: null,
      practiceNext: [],
      leftOut: { unrated: 0, notInCatalogue: 0, otherJudge: 0 },
      unmappedTags: 0,
      catalogueFetchedAt: "2026-12-01T10:00:00.000Z",
    });
    vi.mocked(api.listProblems).mockResolvedValue([
      {
        id: 1,
        judge: "codeforces",
        externalId: "1/A",
        name: "In topic",
        rating: 1000,
        status: "broken",
        topics: ["dp"],
      },
      {
        id: 2,
        judge: "codeforces",
        externalId: "2/B",
        name: "Other topic",
        rating: 1000,
        status: "broken",
        topics: ["graphs"],
      },
    ] as unknown as Awaited<ReturnType<typeof api.listProblems>>);
    render(<AppShell />);
    fireEvent.click(screen.getByRole("button", { name: "Topics" }));
    const row = await screen.findByRole("listitem", { name: /^dp/ });
    fireEvent.click(row);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(
      "Problems",
    );
    expect(await screen.findByText("In topic")).toBeTruthy();
    expect(screen.queryByText("Other topic")).toBeNull();
  });
});
