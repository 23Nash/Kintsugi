// Pure state machine for the "Your level" field in Settings.
import type { ApiError, Settings } from "../../lib/api";

export type LevelReady = {
  status: "ready";
  settings: Settings;
  /** The worked-out level shown as the placeholder; null if it could not be read. */
  inferred: number | null;
  /** The field's text; empty means the level is worked out. */
  draft: string;
  /** The level being saved (null clears it), or null when idle. */
  saving: { level: number | null } | null;
  error: ApiError | null;
};

export type LevelState =
  { status: "loading" } | { status: "failed"; error: ApiError } | LevelReady;

export type LevelEvent =
  | { type: "loaded"; settings: Settings; inferred: number | null }
  | { type: "loadFailed"; error: ApiError }
  | { type: "inferredRefreshed"; inferred: number | null }
  | { type: "draftChanged"; draft: string }
  | { type: "saveRequested" }
  | { type: "saved"; settings: Settings; inferred: number | null }
  | { type: "saveFailed"; error: ApiError };

export const initialLevelState: LevelState = { status: "loading" };

function draftOf(settings: Settings): string {
  return settings.levelOverride === null ? "" : String(settings.levelOverride);
}

function ready(settings: Settings, inferred: number | null): LevelReady {
  return {
    status: "ready",
    settings,
    inferred,
    draft: draftOf(settings),
    saving: null,
    error: null,
  };
}

export function isLevelDirty(state: LevelReady): boolean {
  return state.draft.trim() !== draftOf(state.settings);
}

export function levelReducer(state: LevelState, event: LevelEvent): LevelState {
  if (state.status === "loading") {
    if (event.type === "loaded") return ready(event.settings, event.inferred);
    if (event.type === "loadFailed")
      return { status: "failed", error: event.error };
    return state;
  }
  if (state.status === "failed") return state;
  switch (event.type) {
    case "inferredRefreshed":
      return { ...state, inferred: event.inferred };
    case "draftChanged":
      return { ...state, draft: event.draft, error: null };
    case "saveRequested": {
      if (state.saving !== null) return state;
      const text = state.draft.trim();
      if (text === "")
        return { ...state, saving: { level: null }, error: null };
      const level = Number(text);
      if (!Number.isInteger(level)) {
        return {
          ...state,
          error: {
            kind: "validation",
            message: "Enter a whole number from 0 to 4000, or leave it empty.",
            field: "levelOverride",
          },
        };
      }
      // Out-of-range values go to the backend, which owns the 0 to 4000 rule.
      return { ...state, saving: { level }, error: null };
    }
    case "saved":
      return ready(event.settings, event.inferred);
    case "saveFailed":
      return { ...state, saving: null, error: event.error };
    default:
      return state;
  }
}
