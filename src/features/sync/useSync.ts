import { useCallback, useEffect, useReducer } from "react";
import { onSyncStatus, startSync, syncStatus, toApiError } from "../../lib/api";
import { initialSyncState, syncReducer, type SyncState } from "./syncMachine";

/** Sync status for the whole app: the first read, live events, and starting. */
export function useSync(): { state: SyncState; start: () => void } {
  const [state, dispatch] = useReducer(syncReducer, initialSyncState);

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    onSyncStatus((status) => {
      if (!cancelled) dispatch({ type: "statusChanged", status });
    }).then(
      (stop) => {
        if (cancelled) stop();
        else unlisten = stop;
      },
      (error: unknown) => {
        if (!cancelled) dispatch({ type: "failed", error: toApiError(error) });
      },
    );
    syncStatus().then(
      (status) => {
        if (!cancelled) dispatch({ type: "statusLoaded", status });
      },
      (error: unknown) => {
        if (!cancelled) dispatch({ type: "failed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    if (state.request !== "starting") return;
    let cancelled = false;
    startSync().then(
      (result) => {
        if (!cancelled) dispatch({ type: "startAccepted", result });
      },
      (error: unknown) => {
        if (!cancelled) dispatch({ type: "failed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [state.request]);

  const start = useCallback(() => dispatch({ type: "startRequested" }), []);
  return { state, start };
}
