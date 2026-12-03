import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { PracticePage } from "./PracticePage";
import type { PracticeIncoming } from "./usePracticeEvents";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    listFolders: vi.fn(),
    practiceStatus: vi.fn(),
    openInZed: vi.fn(),
    openProblemPage: vi.fn(),
    getFolder: vi.fn(),
    runTests: vi.fn(),
    onPracticeRun: vi.fn(),
  };
});

beforeEach(() => {
  vi.mocked(api.getFolder).mockImplementation(async (id) => ({
    folder: folder(id),
    report: null,
  }));
  vi.mocked(api.onPracticeRun).mockResolvedValue(() => {});
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function folder(id: number, partial: Partial<api.Folder> = {}): api.Folder {
  return {
    id,
    judge: "codeforces",
    externalId: `${id}/A`,
    name: `Problem ${id}`,
    url: `https://codeforces.com/contest/${id}/problem/A`,
    path: `C:\\Solutions\\codeforces\\${id}A`,
    sourceFile: "Main.java",
    timeLimitMs: 1500,
    memoryLimitMb: 256,
    interactive: false,
    inputKind: "stdin",
    outputKind: "stdout",
    runsOffReason: null,
    createdAt: "2026-12-02T10:00:00.000Z",
    ...partial,
  };
}

function status(listener: api.ListenerStatus): api.PracticeStatus {
  return {
    listener,
    solutionsRoot: "C:\\Solutions",
    zed: { found: true, path: "C:\\Zed\\zed.exe" },
    jdk: { found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" },
  };
}

describe("PracticePage", () => {
  it("lists folders newest first with the listener status and the first selected", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    const list = await screen.findByRole("list", { name: "Solution folders" });
    const buttons = list.querySelectorAll("button");
    expect(buttons[0].textContent).toContain("Problem 2");
    expect(buttons[1].textContent).toContain("Problem 1");
    expect(buttons[0].getAttribute("aria-current")).toBe("true");
    expect(screen.getByRole("status").textContent).toBe(
      "Listening on 127.0.0.1:1327",
    );
    expect(screen.getByText("1500 ms")).toBeTruthy();
  });

  it("selects a folder on click", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: /Problem 1/ }));

    expect(
      screen.getByRole("heading", { name: "Problem 1", level: 2 }),
    ).toBeTruthy();
  });

  it("selects a newly received folder through the incoming event", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    const first: PracticeIncoming = {
      seq: 1,
      kind: "received",
      folder: folder(1),
    };
    const { rerender } = render(<PracticePage incoming={first} />);
    await screen.findByRole("list", { name: "Solution folders" });

    rerender(
      <PracticePage
        incoming={{ seq: 2, kind: "received", folder: folder(5) }}
      />,
    );

    const current = await screen.findByRole("button", { name: /Problem 5/ });
    expect(current.getAttribute("aria-current")).toBe("true");
    expect(
      screen.getByRole("heading", { name: "Problem 5", level: 2 }),
    ).toBeTruthy();
  });

  it("shows a message that names the page, and dismisses it", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    const url = "https://atcoder.jp/contests/abc300/tasks/abc300_a";

    render(
      <PracticePage
        incoming={{ seq: 1, kind: "rejected", message: `Can't use ${url}` }}
      />,
    );

    expect((await screen.findByRole("alert")).textContent).toContain(url);
    fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says when the port is in use", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "portInUse", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    expect((await screen.findByRole("status")).textContent).toContain(
      "Port 1327 in use",
    );
    expect(screen.getByText("No Solution folders yet")).toBeTruthy();
  });

  it("opens the selected folder in Zed", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    vi.mocked(api.openInZed).mockResolvedValue(undefined);

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: "Open in Zed" }));

    await waitFor(() => expect(api.openInZed).toHaveBeenCalledWith(2));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("opens a HackerRank folder's problem page on its judge", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([
      folder(1, {
        judge: "hackerrank",
        externalId: "solve-me-first",
        sourceFile: "Solution.java",
      }),
    ]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    vi.mocked(api.openProblemPage).mockResolvedValue(undefined);

    render(<PracticePage incoming={null} />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Open on judge" }),
    );

    await waitFor(() =>
      expect(api.openProblemPage).toHaveBeenCalledWith(
        "hackerrank",
        "solve-me-first",
      ),
    );
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows the toolMissing error when Zed is not installed", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    vi.mocked(api.openInZed).mockRejectedValue({
      kind: "toolMissing",
      message: "Zed was not found. Install Zed, or add its folder to PATH.",
    });

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: "Open in Zed" }));

    expect((await screen.findByRole("alert")).textContent).toContain(
      "Zed was not found",
    );
  });

  it("explains why local runs are off", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([
      folder(1, { runsOffReason: "this problem is interactive" }),
    ]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    expect(
      (await screen.findByText(/Local runs are off/)).textContent,
    ).toContain("this problem is interactive");
  });

  it("shows a load failure with a retry", async () => {
    vi.mocked(api.listFolders).mockRejectedValue({
      kind: "database",
      message: "disk gone",
    });
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "stopped" }),
    );

    render(<PracticePage incoming={null} />);

    expect((await screen.findByRole("alert")).textContent).toContain(
      "disk gone",
    );
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
  });

  const failing: api.RunReport = {
    kind: "results",
    results: [
      {
        number: 1,
        status: "pass",
        input: "1",
        expected: "1",
        actual: "1",
        stderr: "",
        elapsedMs: 40,
      },
      {
        number: 2,
        status: "fail",
        input: "5 6",
        expected: "11",
        actual: "12",
        stderr: "warn: x",
        elapsedMs: 60,
      },
    ],
  };

  async function renderReady(folders: api.Folder[]) {
    vi.mocked(api.listFolders).mockResolvedValue(folders);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    render(<PracticePage incoming={null} />);
    await screen.findByRole("list", { name: "Solution folders" });
  }

  it("runs the tests and shows each result, the failed input, expected, actual and stderr", async () => {
    vi.mocked(api.runTests).mockResolvedValue(failing);
    await renderReady([folder(1)]);

    fireEvent.click(screen.getByRole("button", { name: "Run tests" }));

    expect(await screen.findByText("Test 2")).toBeTruthy();
    expect(api.runTests).toHaveBeenCalledWith(1);
    expect(screen.getByText("Test 1")).toBeTruthy();
    expect(screen.getByText("5 6")).toBeTruthy();
    expect(screen.getByText("11")).toBeTruthy();
    expect(screen.getByText("12")).toBeTruthy();
    expect(screen.getByText("warn: x")).toBeTruthy();
    expect(screen.getByText("Fail")).toBeTruthy();
    expect(screen.getByText("Pass")).toBeTruthy();
    expect(document.querySelector("[aria-live]")?.textContent).toBe(
      "1 of 2 tests passed.",
    );
  });

  it("shows the compiler output on a compile error", async () => {
    vi.mocked(api.runTests).mockResolvedValue({
      kind: "compileError",
      output: "Main.java:3: error: ';' expected",
    });
    await renderReady([folder(1)]);

    fireEvent.click(screen.getByRole("button", { name: "Run tests" }));

    expect(await screen.findByText(/';' expected/)).toBeTruthy();
    expect(document.querySelector("[aria-live]")?.textContent).toBe(
      "Compile error.",
    );
  });

  it("shows a missing JDK as a message", async () => {
    vi.mocked(api.runTests).mockRejectedValue({
      kind: "toolMissing",
      message: "No JDK 21 or newer was found.",
    });
    await renderReady([folder(1)]);

    fireEvent.click(screen.getByRole("button", { name: "Run tests" }));

    expect((await screen.findByRole("alert")).textContent).toContain(
      "No JDK 21 or newer was found.",
    );
  });

  it("turns Run tests off for a folder whose runs are off", async () => {
    await renderReady([
      folder(1, {
        interactive: true,
        runsOffReason: "this problem is interactive",
      }),
    ]);

    expect(
      (screen.getByRole("button", { name: "Run tests" }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);
    expect(screen.getByText(/this problem is interactive/)).toBeTruthy();
    expect(api.runTests).not.toHaveBeenCalled();
  });

  it("loads the kept report for the selected folder and takes pushed reports", async () => {
    vi.mocked(api.getFolder).mockResolvedValue({
      folder: folder(1),
      report: failing,
    });
    let push: (r: api.FolderReport) => void = () => {};
    vi.mocked(api.onPracticeRun).mockImplementation(async (handler) => {
      push = handler;
      return () => {};
    });
    await renderReady([folder(1)]);

    expect(await screen.findByText("Test 2")).toBeTruthy();

    act(() =>
      push({ folderId: 1, report: { kind: "compileError", output: "boom" } }),
    );
    expect(await screen.findByText("boom")).toBeTruthy();
  });
});
