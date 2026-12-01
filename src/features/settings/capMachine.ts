// Pure state machine for the daily review cap field in Settings.
import type { ApiError, Settings } from "../../lib/api";

export type CapReady = {
  status: "ready";
  settings: Settings;
  /** The numeric field's text. */
  draft: string;
  /** The cap being saved, or null when idle. */
  saving: number | null;
  error: ApiError | null;
};

export type CapState =
  { status: "loading" } | { status: "failed"; error: ApiError } | CapReady;

export type CapEvent =
  | { type: "loaded"; settings: Settings }
  | { type: "loadFailed"; error: ApiError }
  | { type: "draftChanged"; draft: string }
  | { type: "saveRequested" }
  | { type: "saved"; settings: Settings }
  | { type: "saveFailed"; error: ApiError };

export const initialCapState: CapState = { status: "loading" };

function ready(settings: Settings): CapReady {
  return {
    status: "ready",
    settings,
    draft: String(settings.dailyCap),
    saving: null,
    error: null,
  };
}

export function capReducer(state: CapState, event: CapEvent): CapState {
  if (state.status === "loading") {
    if (event.type === "loaded") return ready(event.settings);
    if (event.type === "loadFailed")
      return { status: "failed", error: event.error };
    return state;
  }
  if (state.status === "failed") return state;
  switch (event.type) {
    case "draftChanged":
      return { ...state, draft: event.draft, error: null };
    case "saveRequested": {
      if (state.saving !== null) return state;
      const text = state.draft.trim();
      const cap = Number(text);
      if (text === "" || !Number.isInteger(cap)) {
        return {
          ...state,
          error: {
            kind: "validation",
            message: "Enter a whole number from 1 to 20.",
            field: "dailyCap",
          },
        };
      }
      // Out-of-range values go to the backend, which owns the 1 to 20 rule.
      return { ...state, saving: cap, error: null };
    }
    case "saved":
      return ready(event.settings);
    case "saveFailed":
      return { ...state, saving: null, error: event.error };
    default:
      return state;
  }
}
