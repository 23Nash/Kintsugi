// Pure state for the Practice screen. No React, no I/O.
import type {
  ApiError,
  Folder,
  ListenerStatus,
  ZedStatus,
} from "../../lib/api";

export type PracticeState =
  | {
      status: "loading";
      /** The latest folder received while loading; selected once the list arrives. */
      received: Folder | null;
      message: string | null;
    }
  | { status: "failed"; error: ApiError }
  | {
      status: "ready";
      /** Newest first. */
      folders: Folder[];
      selectedId: number | null;
      listener: ListenerStatus;
      /** The folder being opened in Zed, while the request is in flight. */
      opening: number | null;
      /** Why the last received problem got no folder, or why Zed did not open. */
      message: string | null;
    };

export type PracticeEvent =
  | { type: "loaded"; folders: Folder[]; listener: ListenerStatus }
  | { type: "loadFailed"; error: ApiError }
  | { type: "reload" }
  | { type: "received"; folder: Folder }
  | { type: "rejected"; message: string }
  | { type: "selected"; id: number }
  | { type: "openRequested" }
  | { type: "opened" }
  | { type: "openFailed"; error: ApiError }
  | { type: "messageDismissed" };

export const initialPracticeState: PracticeState = {
  status: "loading",
  received: null,
  message: null,
};

/** Puts the folder in the list (kept in place when already there). */
function withFolder(folders: Folder[], folder: Folder): Folder[] {
  return folders.some((f) => f.id === folder.id)
    ? folders.map((f) => (f.id === folder.id ? folder : f))
    : [folder, ...folders];
}

export function practiceReducer(
  state: PracticeState,
  event: PracticeEvent,
): PracticeState {
  switch (state.status) {
    case "loading":
      switch (event.type) {
        case "loaded": {
          const folders = state.received
            ? withFolder(event.folders, state.received)
            : event.folders;
          return {
            status: "ready",
            folders,
            selectedId: state.received?.id ?? folders[0]?.id ?? null,
            listener: event.listener,
            opening: null,
            message: state.message,
          };
        }
        case "loadFailed":
          return { status: "failed", error: event.error };
        case "received":
          return { ...state, received: event.folder, message: null };
        case "rejected":
          return { ...state, message: event.message };
        default:
          return state;
      }
    case "failed":
      return event.type === "reload"
        ? { status: "loading", received: null, message: null }
        : state;
    case "ready":
      switch (event.type) {
        case "received":
          return {
            ...state,
            folders: withFolder(state.folders, event.folder),
            selectedId: event.folder.id,
            message: null,
          };
        case "rejected":
          return { ...state, message: event.message };
        case "selected":
          return state.folders.some((f) => f.id === event.id)
            ? { ...state, selectedId: event.id }
            : state;
        case "openRequested":
          return state.selectedId === null || state.opening !== null
            ? state
            : { ...state, opening: state.selectedId, message: null };
        case "opened":
          return { ...state, opening: null };
        case "openFailed":
          return { ...state, opening: null, message: event.error.message };
        case "messageDismissed":
          return { ...state, message: null };
        case "reload":
          return { status: "loading", received: null, message: null };
        default:
          return state;
      }
  }
}

/** One line for Zed, for Settings. */
export function zedText(zed: ZedStatus): string {
  return zed.found && zed.path
    ? `Zed found: ${zed.path}`
    : "Zed not found. Install Zed, or add its folder to PATH.";
}

/** One line for the listener, shared by Practice and Settings. */
export function listenerText(listener: ListenerStatus): string {
  switch (listener.state) {
    case "listening":
      return `Listening on 127.0.0.1:${listener.port}`;
    case "portInUse":
      return `Port ${listener.port} in use. Another program holds it; pick a different port in Settings.`;
    case "stopped":
      return "Not listening";
  }
}
