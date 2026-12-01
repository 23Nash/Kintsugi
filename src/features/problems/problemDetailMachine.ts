// Pure state machine for one problem's detail. No React, no I/O.
import type { ApiError, OwnerAction, ProblemDetail } from "../../lib/api";

export type DetailState =
  | { status: "loading" }
  | {
      status: "ready";
      detail: ProblemDetail;
      acting: OwnerAction | null;
      /** The last Skip or Unskip failure, shown beside the detail. */
      actionError: ApiError | null;
    }
  | { status: "notFound" }
  | { status: "failed"; error: ApiError };

export type DetailEvent =
  | { type: "load" }
  | { type: "loaded"; detail: ProblemDetail }
  | { type: "loadFailed"; error: ApiError }
  | { type: "actRequested"; action: OwnerAction }
  | { type: "acted" }
  | { type: "actFailed"; error: ApiError };

export const initialDetailState: DetailState = { status: "loading" };

export function detailReducer(
  state: DetailState,
  event: DetailEvent,
): DetailState {
  switch (event.type) {
    case "load":
      return { status: "loading" };
    case "loaded":
      return state.status === "loading"
        ? {
            status: "ready",
            detail: event.detail,
            acting: null,
            actionError: null,
          }
        : state;
    case "loadFailed":
      if (state.status !== "loading") return state;
      return event.error.kind === "notFound"
        ? { status: "notFound" }
        : { status: "failed", error: event.error };
    case "actRequested":
      return state.status === "ready" && state.acting === null
        ? { ...state, acting: event.action, actionError: null }
        : state;
    case "acted":
      // Refresh the detail so the status reflects the action.
      return state.status === "ready" && state.acting !== null
        ? { status: "loading" }
        : state;
    case "actFailed":
      return state.status === "ready" && state.acting !== null
        ? { ...state, acting: null, actionError: event.error }
        : state;
  }
}
