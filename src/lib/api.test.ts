import { afterEach, describe, expect, it, vi } from "vitest";

// Hoisted mocks, so the test never imports Tauri itself (see eslint.config.js).
const { mockedInvoke, mockedListen } = vi.hoisted(() => ({
  mockedInvoke: vi.fn(),
  mockedListen: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mockedInvoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mockedListen }));

import * as api from "./api";
import { API_ERROR_KINDS, toApiError } from "./api";

afterEach(() => {
  vi.resetAllMocks();
});

describe("api error kinds", () => {
  // Drift test: the Rust counterpart is `serialises_the_exact_kind_list` in
  // `src-tauri/src/error.rs`. Change both lists and both tests together.
  it("lists the error kinds", () => {
    expect([...API_ERROR_KINDS]).toEqual([
      "databaseUnavailable",
      "database",
      "validation",
      "notFound",
      "network",
      "rateLimited",
      "upstream",
      "cancelled",
      "internal",
    ]);
  });

  it("keeps every listed kind", () => {
    for (const kind of API_ERROR_KINDS) {
      expect(toApiError({ kind, message: "m" })).toEqual({
        kind,
        message: "m",
      });
    }
  });

  it("keeps field", () => {
    expect(
      toApiError({ kind: "validation", message: "m", field: "handle" }),
    ).toEqual({ kind: "validation", message: "m", field: "handle" });
  });

  it("maps unknown kinds to unknown", () => {
    expect(toApiError({ kind: "busy", message: "m" })).toEqual({
      kind: "unknown",
      message: "m",
    });
    expect(toApiError("boom")).toEqual({ kind: "unknown", message: "boom" });
  });
});

describe("command wrappers", () => {
  it("sends each command its name and camelCase arguments", async () => {
    mockedInvoke.mockResolvedValue(undefined);
    const offset = api.utcOffsetSecs();

    await api.listAccounts();
    await api.addAccount("tourist");
    await api.removeAccount(3);
    await api.getSettings();
    await api.setDailyCap(4);
    await api.setTrackFailuresSince("2026-12-01");
    await api.setTrackFailuresSince(null);
    await api.syncStatus();
    await api.startSync();
    await api.listProblems();
    await api.getProblem(5);
    await api.todayQueue();
    await api.recordAction(7, "snooze");
    await api.recordAction(7, "editorial");

    expect(mockedInvoke.mock.calls).toEqual([
      ["list_accounts", undefined],
      ["add_account", { handle: "tourist" }],
      ["remove_account", { id: 3 }],
      ["get_settings", undefined],
      ["set_daily_cap", { cap: 4 }],
      ["set_track_failures_since", { date: "2026-12-01" }],
      ["set_track_failures_since", { date: null }],
      ["sync_status", undefined],
      ["start_sync", undefined],
      ["list_problems", undefined],
      ["get_problem", { id: 5 }],
      ["today_queue", { utcOffsetSecs: offset }],
      [
        "record_action",
        { problemId: 7, action: "snooze", utcOffsetSecs: offset },
      ],
      [
        "record_action",
        { problemId: 7, action: "editorial", utcOffsetSecs: offset },
      ],
    ]);
  });

  it("rejects with an ApiError", async () => {
    mockedInvoke.mockRejectedValue({
      kind: "validation",
      message: "Codeforces has no user",
      field: "handle",
    });

    await expect(api.addAccount("nobody")).rejects.toEqual({
      kind: "validation",
      message: "Codeforces has no user",
      field: "handle",
    });
  });

  it("passes sync status events to the handler", async () => {
    const unlisten = vi.fn();
    mockedListen.mockResolvedValue(unlisten);
    const seen: api.SyncStatus[] = [];

    const stop = await api.onSyncStatus((s) => seen.push(s));
    const [name, callback] = mockedListen.mock.calls[0];
    const status: api.SyncStatus = {
      seq: 2,
      running: true,
      fetched: 10,
      inserted: 4,
      lastFinishedAt: null,
      errors: [],
      warnings: [],
    };
    callback({ event: "sync://status", id: 1, payload: status });

    expect(name).toBe("sync://status");
    expect(seen).toEqual([status]);
    expect(stop).toBe(unlisten);
  });

  it("gives the UTC offset in seconds east of UTC", () => {
    const ist = { getTimezoneOffset: () => -330 } as Date;
    const pst = { getTimezoneOffset: () => 480 } as Date;
    expect(api.utcOffsetSecs(ist)).toBe(19800);
    expect(api.utcOffsetSecs(pst)).toBe(-28800);
  });
});
