import { describe, expect, it } from "vitest";
import type { Folder } from "../../lib/api";
import {
  initialPracticeState,
  listenerText,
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
    message: null,
  };
}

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

describe("listenerText", () => {
  it("says what the listener does", () => {
    expect(listenerText(listening)).toBe("Listening on 127.0.0.1:1327");
    expect(listenerText({ state: "portInUse", port: 1327 })).toContain(
      "Port 1327 in use",
    );
    expect(listenerText({ state: "stopped" })).toBe("Not listening");
  });
});
