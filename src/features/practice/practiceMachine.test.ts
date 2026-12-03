import { describe, expect, it } from "vitest";
import type { Folder, RunReport } from "../../lib/api";
import {
  initialPracticeState,
  jdkText,
  listenerText,
  reportSummary,
  zedText,
  practiceReducer,
  type PracticeState,
} from "./practiceMachine";

function folder(id: number): Folder {
  return {
    id,
    judge: "codeforces",
    externalId: `${id}/A`,
    name: `Problem ${id}`,
    url: `https://codeforces.com/contest/${id}/problem/A`,
    path: `C:\\Solutions\\codeforces\\${id}A`,
    sourceFile: "Main.java",
    timeLimitMs: 1000,
    memoryLimitMb: 256,
    interactive: false,
    inputKind: "stdin",
    outputKind: "stdout",
    runsOffReason: null,
    createdAt: "2026-12-02T10:00:00.000Z",
  };
}

const listening = { state: "listening", port: 1327 } as const;

function ready(folders: Folder[], selectedId: number | null): PracticeState {
  return {
    status: "ready",
    folders,
    selectedId,
    listener: listening,
    opening: null,
    openingJudge: null,
    running: null,
    reports: {},
    announcement: "",
    message: null,
  };
}

const results: RunReport = {
  kind: "results",
  results: [
    {
      number: 1,
      status: "pass",
      input: "1",
      expected: "1",
      actual: "1",
      stderr: "",
      elapsedMs: 10,
    },
    {
      number: 2,
      status: "fail",
      input: "2",
      expected: "2",
      actual: "3",
      stderr: "",
      elapsedMs: 10,
    },
  ],
};

describe("practiceReducer", () => {
  it("selects the newest folder when the list loads", () => {
    const next = practiceReducer(initialPracticeState, {
      type: "loaded",
      folders: [folder(2), folder(1)],
      listener: listening,
    });
    expect(next).toEqual(ready([folder(2), folder(1)], 2));
  });

  it("selects a received folder and puts a new one first", () => {
    const next = practiceReducer(ready([folder(1)], 1), {
      type: "received",
      folder: folder(2),
    });
    expect(next).toEqual(ready([folder(2), folder(1)], 2));
  });

  it("selects a reused folder without moving it", () => {
    const next = practiceReducer(ready([folder(2), folder(1)], 2), {
      type: "received",
      folder: folder(1),
    });
    expect(next).toEqual(ready([folder(2), folder(1)], 1));
  });

  it("keeps a folder received during loading and selects it", () => {
    const loading = practiceReducer(initialPracticeState, {
      type: "received",
      folder: folder(3),
    });
    const next = practiceReducer(loading, {
      type: "loaded",
      folders: [folder(3), folder(1)],
      listener: listening,
    });
    expect(next).toEqual(ready([folder(3), folder(1)], 3));
  });

  it("shows a rejection message until dismissed or a folder arrives", () => {
    const shown = practiceReducer(ready([], null), {
      type: "rejected",
      message: "Can't make a folder for https://x.test",
    });
    expect(shown).toMatchObject({
      message: "Can't make a folder for https://x.test",
    });
    expect(practiceReducer(shown, { type: "messageDismissed" })).toMatchObject({
      message: null,
    });
    expect(
      practiceReducer(shown, { type: "received", folder: folder(1) }),
    ).toMatchObject({ message: null });
  });

  it("opens the selected folder in Zed once, and shows why it failed", () => {
    const state = ready([folder(2), folder(1)], 2);
    const opening = practiceReducer(state, { type: "openRequested" });
    expect(opening).toMatchObject({ opening: 2 });
    expect(practiceReducer(opening, { type: "openRequested" })).toBe(opening);
    expect(practiceReducer(opening, { type: "opened" })).toEqual(state);
    expect(
      practiceReducer(opening, {
        type: "openFailed",
        error: { kind: "toolMissing", message: "Zed was not found." },
      }),
    ).toMatchObject({ opening: null, message: "Zed was not found." });
    expect(
      practiceReducer(ready([], null), { type: "openRequested" }),
    ).toMatchObject({ opening: null });
  });

  it("opens the selected folder's problem page once, and shows why it failed", () => {
    const state = ready([folder(2), folder(1)], 2);
    const opening = practiceReducer(state, { type: "judgeRequested" });
    expect(opening).toMatchObject({ openingJudge: 2 });
    expect(practiceReducer(opening, { type: "judgeRequested" })).toBe(opening);
    expect(practiceReducer(opening, { type: "judgeOpened" })).toEqual(state);
    expect(
      practiceReducer(opening, {
        type: "judgeFailed",
        error: { kind: "notFound", message: "Not found." },
      }),
    ).toMatchObject({ openingJudge: null, message: "Not found." });
    expect(
      practiceReducer(ready([], null), { type: "judgeRequested" }),
    ).toMatchObject({ openingJudge: null });
  });

  it("ignores a selection of an unknown folder", () => {
    const state = ready([folder(1)], 1);
    expect(practiceReducer(state, { type: "selected", id: 9 })).toBe(state);
  });

  it("fails and reloads", () => {
    const failed = practiceReducer(initialPracticeState, {
      type: "loadFailed",
      error: { kind: "database", message: "boom" },
    });
    expect(failed.status).toBe("failed");
    expect(practiceReducer(failed, { type: "reload" }).status).toBe("loading");
  });
});

describe("zedText", () => {
  it("shows the path, or what to install", () => {
    expect(zedText({ found: true, path: "C:\\Zed\\zed.exe" })).toBe(
      "Zed found: C:\\Zed\\zed.exe",
    );
    expect(zedText({ found: false, path: null })).toContain("Install Zed");
  });
});

describe("listenerText", () => {
  it("says what the listener does", () => {
    expect(listenerText(listening)).toBe("Listening on 127.0.0.1:1327");
    expect(listenerText({ state: "portInUse", port: 1327 })).toContain(
      "Port 1327 in use",
    );
    expect(listenerText({ state: "stopped" })).toBe("Not listening");
  });
});

describe("practiceReducer local runs", () => {
  it("runs the selected folder once at a time and keeps its report", () => {
    const running = practiceReducer(ready([folder(1)], 1), {
      type: "runRequested",
    });
    expect(running).toMatchObject({ running: 1, message: null });
    expect(practiceReducer(running, { type: "runRequested" })).toBe(running);
    const done = practiceReducer(running, {
      type: "runFinished",
      folderId: 1,
      report: results,
    });
    expect(done).toMatchObject({ running: null, reports: { 1: results } });
  });

  it("does not run with no folder selected", () => {
    const state = ready([], null);
    expect(practiceReducer(state, { type: "runRequested" })).toBe(state);
  });

  it("shows a failed run's message, such as a missing JDK", () => {
    const running = practiceReducer(ready([folder(1)], 1), {
      type: "runRequested",
    });
    const next = practiceReducer(running, {
      type: "runFailed",
      error: { kind: "toolMissing", message: "No JDK 21 or newer was found." },
    });
    expect(next).toMatchObject({
      running: null,
      message: "No JDK 21 or newer was found.",
    });
  });

  it("lets a pushed report replace the held one but not a fetched one", () => {
    const old: RunReport = { kind: "compileError", output: "old" };
    const held = practiceReducer(ready([folder(1)], 1), {
      type: "reportReceived",
      folderId: 1,
      report: old,
    });
    const fetched = practiceReducer(held, {
      type: "reportLoaded",
      folderId: 1,
      report: results,
    });
    expect(fetched).toBe(held);
    const pushed = practiceReducer(held, {
      type: "reportReceived",
      folderId: 1,
      report: results,
    });
    expect(pushed).toMatchObject({ reports: { 1: results } });
    const loaded = practiceReducer(ready([folder(1)], 1), {
      type: "reportLoaded",
      folderId: 1,
      report: results,
    });
    expect(loaded).toMatchObject({ reports: { 1: results } });
  });

  it("announces a new result, but not a held one when the owner switches folders", () => {
    const state = ready([folder(2), folder(1)], 2);
    const loaded = practiceReducer(state, {
      type: "reportLoaded",
      folderId: 1,
      report: results,
    });
    expect(loaded).toMatchObject({ announcement: "" });
    const finished = practiceReducer(loaded, {
      type: "runFinished",
      folderId: 2,
      report: results,
    });
    expect(finished).toMatchObject({ announcement: "1 of 2 tests passed." });
    const switched = practiceReducer(finished, { type: "selected", id: 1 });
    expect(switched).toMatchObject({ announcement: "1 of 2 tests passed." });
    const pushed = practiceReducer(switched, {
      type: "reportReceived",
      folderId: 1,
      report: { kind: "compileError", output: "x" },
    });
    expect(pushed).toMatchObject({ announcement: "Compile error." });
  });
});

describe("reportSummary", () => {
  it("counts passes and says what else happened", () => {
    expect(reportSummary(results)).toBe("1 of 2 tests passed.");
    expect(reportSummary({ kind: "results", results: [] })).toBe(
      "No tests found in the folder.",
    );
    expect(reportSummary({ kind: "compileError", output: "x" })).toBe(
      "Compile error.",
    );
    expect(
      reportSummary({
        kind: "runsDisabled",
        reason: "this problem is interactive",
      }),
    ).toBe("Local runs are off: this problem is interactive.");
    if (results.kind !== "results") throw new Error("fixture");
    expect(
      reportSummary({
        kind: "results",
        results: [{ ...results.results[0], status: "slow" }],
      }),
    ).toBe("0 of 1 test passed, 1 slow.");
  });
});

describe("jdkText", () => {
  it("names the version and path, or says what to do", () => {
    expect(
      jdkText({ found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" }),
    ).toBe("JDK 25.0.1 found: /opt/jdk/bin/javac");
    expect(jdkText({ found: false, version: null, path: null })).toContain(
      "No JDK 21 or newer found",
    );
  });
});
