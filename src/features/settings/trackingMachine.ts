// Pure state machine for the "track failures since" field in Settings.
import type { ApiError, Settings } from "../../lib/api";

export type TrackingReady = {
  status: "ready";
  settings: Settings;
  /** The date field, `YYYY-MM-DD`; empty means "use the default". */
  draft: string;
  /** The request in flight: a date to set, or null to restore the default. */
  saving: { date: string | null } | null;
  error: ApiError | null;
};

export type TrackingState =
  { status: "loading" } | { status: "failed"; error: ApiError } | TrackingReady;

export type TrackingEvent =
  | { type: "loaded"; settings: Settings }
  | { type: "loadFailed"; error: ApiError }
  | { type: "reload" }
  | { type: "draftChanged"; draft: string }
  | { type: "saveRequested" }
  | { type: "resetRequested" }
  | { type: "saved"; settings: Settings }
  | { type: "saveFailed"; error: ApiError };

export const initialTrackingState: TrackingState = { status: "loading" };

/** The date part of the effective cutoff, or "" when there is none. */
export function draftFor(settings: Settings): string {
  return settings.effectiveTrackFailuresSince?.slice(0, 10) ?? "";
}

/** True when the field differs from what is in force, so Save has work to do. */
export function isDirty(state: TrackingReady): boolean {
  return state.draft.trim() !== draftFor(state.settings);
}

function ready(settings: Settings): TrackingReady {
  return {
    status: "ready",
    settings,
    draft: draftFor(settings),
    saving: null,
    error: null,
  };
}

export function trackingReducer(
  state: TrackingState,
  event: TrackingEvent,
): TrackingState {
  if (state.status === "loading") {
    if (event.type === "loaded") return ready(event.settings);
    if (event.type === "loadFailed")
      return { status: "failed", error: event.error };
    return state;
  }
  if (state.status === "failed") {
    return event.type === "reload" ? { status: "loading" } : state;
  }
  switch (event.type) {
    case "reload":
      return { status: "loading" };
    case "draftChanged":
      return { ...state, draft: event.draft, error: null };
    case "saveRequested":
      // An untouched field must not pin the default date as an explicit one.
      if (state.saving || !isDirty(state)) return state;
      return {
        ...state,
        saving: { date: state.draft.trim() || null },
        error: null,
      };
    case "resetRequested":
      if (state.saving) return state;
      return { ...state, saving: { date: null }, error: null };
    case "saved":
      return ready(event.settings);
    case "saveFailed":
      return { ...state, saving: null, error: event.error };
    default:
      return state;
  }
}
