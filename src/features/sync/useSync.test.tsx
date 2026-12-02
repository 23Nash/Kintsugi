import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { useSync } from "./useSync";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    syncStatus: vi.fn(),
    startSync: vi.fn(),
    onSyncStatus: vi.fn(),
  };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

const idle: api.SyncStatus = {
  seq: 1,
  running: false,
  fetched: 0,
  inserted: 0,
  lastFinishedAt: null,
  errors: [],
  warnings: [],
};

describe("useSync", () => {
  it("loads the status, follows events and counts finished runs", async () => {
    let push: (s: api.SyncStatus) => void = () => {};
    const unlisten = vi.fn();
    vi.mocked(api.onSyncStatus).mockImplementation(async (handler) => {
      push = handler;
      return unlisten;
    });
    vi.mocked(api.syncStatus).mockResolvedValue(idle);
    vi.mocked(api.startSync).mockResolvedValue({ alreadyRunning: false });

    const { result, unmount } = renderHook(() => useSync());
    await waitFor(() => expect(result.current.state.status?.seq).toBe(1));

    act(() => result.current.start());
    await waitFor(() => expect(api.startSync).toHaveBeenCalled());
    act(() => push({ ...idle, seq: 2, running: true }));
    act(() => push({ ...idle, seq: 3, running: false, inserted: 4 }));

    expect(result.current.state.finishedRuns).toBe(1);
    expect(result.current.state.status?.inserted).toBe(4);
    unmount();
    expect(unlisten).toHaveBeenCalled();
  });

  it("keeps a failure to start", async () => {
    vi.mocked(api.onSyncStatus).mockResolvedValue(() => {});
    vi.mocked(api.syncStatus).mockResolvedValue(idle);
    vi.mocked(api.startSync).mockRejectedValue({
      kind: "network",
      message: "offline",
    });

    const { result } = renderHook(() => useSync());
    await waitFor(() => expect(result.current.state.status).not.toBeNull());
    act(() => result.current.start());

    await waitFor(() =>
      expect(result.current.state.error?.message).toBe("offline"),
    );
    expect(result.current.state.request).toBe("idle");
  });
});
