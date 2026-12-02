// Pure state machine for the Practice section of Settings: where Solution
// folders go and the Companion listener port. No React, no I/O.
import type { ApiError, PracticeStatus, Settings } from "../../lib/api";

export const MIN_PORT = 1024;
export const MAX_PORT = 65535;

export type PracticeSettingsReady = {
  status: "ready";
  settings: Settings;
  practice: PracticeStatus;
  /** The root field; empty means "use the default". */
  rootDraft: string;
  portDraft: string;
  /** The request in flight. A null path restores the default root. */
  saving:
    | { field: "root"; path: string | null }
    | { field: "port"; port: number }
    | null;
  /** Which field the error belongs to; null for one that is not about a field. */
  error: { field: "root" | "port" | null; message: string } | null;
};

export type PracticeSettingsState =
  | { status: "loading" }
  | { status: "failed"; error: ApiError }
  | PracticeSettingsReady;

export type PracticeSettingsEvent =
  | { type: "loaded"; settings: Settings; practice: PracticeStatus }
  | { type: "loadFailed"; error: ApiError }
  | { type: "reload" }
  | { type: "rootDraftChanged"; draft: string }
  | { type: "portDraftChanged"; draft: string }
  | { type: "saveRootRequested" }
  | { type: "resetRootRequested" }
  | { type: "savePortRequested" }
  | { type: "saved"; settings: Settings; practice: PracticeStatus }
  | { type: "saveFailed"; error: ApiError };

export const initialPracticeSettingsState: PracticeSettingsState = {
  status: "loading",
};

/** The port as a whole number in range, or null. */
export function parsePort(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const port = Number(trimmed);
  return port >= MIN_PORT && port <= MAX_PORT ? port : null;
}

export function isRootDirty(state: PracticeSettingsReady): boolean {
  return state.rootDraft.trim() !== (state.settings.solutionsRoot ?? "");
}

export function isPortDirty(state: PracticeSettingsReady): boolean {
  return state.portDraft.trim() !== String(state.settings.listenerPort);
}

function ready(
  settings: Settings,
  practice: PracticeStatus,
): PracticeSettingsReady {
  return {
    status: "ready",
    settings,
    practice,
    rootDraft: settings.solutionsRoot ?? "",
    portDraft: String(settings.listenerPort),
    saving: null,
    error: null,
  };
}

export function practiceSettingsReducer(
  state: PracticeSettingsState,
  event: PracticeSettingsEvent,
): PracticeSettingsState {
  if (state.status === "loading") {
    if (event.type === "loaded") return ready(event.settings, event.practice);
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
    case "rootDraftChanged":
      return { ...state, rootDraft: event.draft, error: null };
    case "portDraftChanged":
      return { ...state, portDraft: event.draft, error: null };
    case "saveRootRequested":
      if (state.saving || !isRootDirty(state)) return state;
      return {
        ...state,
        saving: { field: "root", path: state.rootDraft.trim() || null },
        error: null,
      };
    case "resetRootRequested":
      if (state.saving) return state;
      return { ...state, saving: { field: "root", path: null }, error: null };
    case "savePortRequested": {
      if (state.saving || !isPortDirty(state)) return state;
      const port = parsePort(state.portDraft);
      if (port === null) {
        return {
          ...state,
          error: {
            field: "port",
            message: `The port must be a whole number from ${MIN_PORT} to ${MAX_PORT}.`,
          },
        };
      }
      return { ...state, saving: { field: "port", port }, error: null };
    }
    case "saved":
      return ready(event.settings, event.practice);
    case "saveFailed": {
      const field =
        event.error.kind === "validation" &&
        event.error.field === "solutionsRoot"
          ? "root"
          : event.error.kind === "validation" &&
              event.error.field === "listenerPort"
            ? "port"
            : null;
      return {
        ...state,
        saving: null,
        error: { field, message: event.error.message },
      };
    }
    default:
      return state;
  }
}
