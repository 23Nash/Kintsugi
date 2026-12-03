import { describe, expect, it } from "vitest";
import type { SyncStatus } from "../../lib/api";
import { initialSyncState, isSyncing, syncReducer } from "./syncMachine";

function status(seq: number, running: boolean): SyncStatus {
  return {
    seq,
    running,
    fetched: 0,
    inserted: 0,
    lastFinishedAt: null,
    errors: [],
    warnings: [],
  };
}

describe("syncReducer", () => {
  it("keeps the newest status and drops stale ones", () => {
    const loaded = syncReducer(initialSyncState, {
      type: "statusLoaded",
      status: status(5, true),
    });
    const stale = syncReducer(loaded, {
      type: "statusChanged",
      status: status(4, false),
    });
    expect(stale).toBe(loaded);
    expect(stale.status?.seq).toBe(5);
  });

  it("counts a run when running turns off", () => {
    let state = syncReducer(initialSyncState, {
      type: "statusLoaded",
      status: status(1, false),
    });
    expect(state.finishedRuns).toBe(0);
    state = syncReducer(state, {
      type: "statusChanged",
      status: status(2, true),
    });
    state = syncReducer(state, {
      type: "statusChanged",
      status: status(3, true),
    });
    state = syncReducer(state, {
      type: "statusChanged",
      status: status(4, false),
    });
    expect(state.finishedRuns).toBe(1);
  });

  it("starts only when nothing is running", () => {
    const idle = syncReducer(initialSyncState, {
      type: "statusLoaded",
      status: status(1, false),
    });
    const starting = syncReducer(idle, { type: "startRequested" });
    expect(starting.request).toBe("starting");
    expect(isSyncing(starting)).toBe(true);
    expect(syncReducer(starting, { type: "startRequested" })).toBe(starting);

    const running = syncReducer(idle, {
      type: "statusChanged",
      status: status(2, true),
    });
    expect(syncReducer(running, { type: "startRequested" })).toBe(running);
  });

  it("records a failure to start and clears it on the next start", () => {
    const starting = syncReducer(initialSyncState, { type: "startRequested" });
    const failed = syncReducer(starting, {
      type: "failed",
      error: { kind: "network", message: "offline" },
    });
    expect(failed.request).toBe("idle");
    expect(failed.error?.message).toBe("offline");
    expect(syncReducer(failed, { type: "startRequested" }).error).toBeNull();
  });

  it("returns to idle once the start is accepted", () => {
    const starting = syncReducer(initialSyncState, { type: "startRequested" });
    const accepted = syncReducer(starting, {
      type: "startAccepted",
      result: { alreadyRunning: false },
    });
    expect(accepted.request).toBe("idle");
  });
});
