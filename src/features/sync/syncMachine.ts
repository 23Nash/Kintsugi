// Pure state machine for the sync indicator. No React, no I/O.
import type { ApiError, StartSync, SyncStatus } from "../../lib/api";

export type SyncState = {
  /** Null until the first status arrives. */
  status: SyncStatus | null;
  request: "idle" | "starting";
  /** Failure to read the status or to start a sync. */
  error: ApiError | null;
  /** Counts syncs seen finishing; screens reload when it changes. */
  finishedRuns: number;
};

export type SyncEvent =
  | { type: "statusLoaded"; status: SyncStatus }
  | { type: "statusChanged"; status: SyncStatus }
  | { type: "startRequested" }
  | { type: "startAccepted"; result: StartSync }
  | { type: "failed"; error: ApiError };

export const initialSyncState: SyncState = {
  status: null,
  request: "idle",
  error: null,
  finishedRuns: 0,
};

export function isSyncing(state: SyncState): boolean {
  return state.request === "starting" || state.status?.running === true;
}

export function syncReducer(state: SyncState, event: SyncEvent): SyncState {
  switch (event.type) {
    case "statusLoaded":
    case "statusChanged": {
      const current = state.status;
      // Events can race the first load; seq only grows, so keep the newest.
      if (current && event.status.seq <= current.seq) return state;
      const finished = current?.running === true && !event.status.running;
      return {
        ...state,
        status: event.status,
        finishedRuns: state.finishedRuns + (finished ? 1 : 0),
      };
    }
    case "startRequested":
      if (isSyncing(state)) return state;
      return { ...state, request: "starting", error: null };
    case "startAccepted":
      return { ...state, request: "idle" };
    case "failed":
      return { ...state, request: "idle", error: event.error };
  }
}
