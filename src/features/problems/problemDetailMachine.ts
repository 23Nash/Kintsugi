// Pure state machine for one problem's detail. No React, no I/O.
import type { ApiError, OwnerAction, ProblemDetail } from "../../lib/api";

export type DetailState =
  /** `notice` is the live-region text carried across the reload that follows an action. */
  | { status: "loading"; notice: string | null }
  | {
      status: "ready";
      detail: ProblemDetail;
      acting: OwnerAction | null;
      /** The inline "I read the editorial" confirm is open. */
      confirmingEditorial: boolean;
      /** Zed is being asked to open this problem's Solution folder. */
      openingZed: boolean;
      /** The problem's page on the judge is being opened in the browser. */
      openingJudge: boolean;
      notice: string | null;
      /** The last action failure, shown beside the detail. */
      actionError: ApiError | null;
    }
  | { status: "notFound" }
  | { status: "failed"; error: ApiError };

export type DetailEvent =
  | { type: "load" }
  | { type: "loaded"; detail: ProblemDetail }
  | { type: "loadFailed"; error: ApiError }
  | { type: "editorialAsked" }
  | { type: "editorialCancelled" }
  | { type: "actRequested"; action: OwnerAction }
  | { type: "zedRequested" }
  | { type: "zedOpened" }
  | { type: "zedFailed"; error: ApiError }
  | { type: "judgeRequested" }
  | { type: "judgeOpened" }
  | { type: "judgeFailed"; error: ApiError }
  | { type: "acted" }
  | { type: "actFailed"; error: ApiError };

export const initialDetailState: DetailState = {
  status: "loading",
  notice: null,
};

const EDITORIAL_NOTICE =
  "Recorded that you read the editorial. It counts as a failure.";

export function detailReducer(
  state: DetailState,
  event: DetailEvent,
): DetailState {
  switch (event.type) {
    case "load":
      return { status: "loading", notice: null };
    case "loaded":
      return state.status === "loading"
        ? {
            status: "ready",
            detail: event.detail,
            acting: null,
            confirmingEditorial: false,
            openingZed: false,
            openingJudge: false,
            notice: state.notice,
            actionError: null,
          }
        : state;
    case "loadFailed":
      if (state.status !== "loading") return state;
      return event.error.kind === "notFound"
        ? { status: "notFound" }
        : { status: "failed", error: event.error };
    case "editorialAsked":
      return state.status === "ready" && state.acting === null
        ? { ...state, confirmingEditorial: true, notice: null }
        : state;
    case "editorialCancelled":
      return state.status === "ready"
        ? { ...state, confirmingEditorial: false }
        : state;
    case "actRequested":
      return state.status === "ready" && state.acting === null
        ? {
            ...state,
            acting: event.action,
            confirmingEditorial: false,
            notice: null,
            actionError: null,
          }
        : state;
    case "zedRequested":
      return state.status === "ready" &&
        state.detail.folder !== null &&
        !state.openingZed
        ? { ...state, openingZed: true, actionError: null }
        : state;
    case "zedOpened":
      return state.status === "ready" ? { ...state, openingZed: false } : state;
    case "zedFailed":
      return state.status === "ready"
        ? { ...state, openingZed: false, actionError: event.error }
        : state;
    case "judgeRequested":
      return state.status === "ready" && !state.openingJudge
        ? { ...state, openingJudge: true, actionError: null }
        : state;
    case "judgeOpened":
      return state.status === "ready"
        ? { ...state, openingJudge: false }
        : state;
    case "judgeFailed":
      return state.status === "ready"
        ? { ...state, openingJudge: false, actionError: event.error }
        : state;
    case "acted":
      // Refresh the detail so the status reflects the action.
      return state.status === "ready" && state.acting !== null
        ? {
            status: "loading",
            notice: state.acting === "editorial" ? EDITORIAL_NOTICE : null,
          }
        : state;
    case "actFailed":
      return state.status === "ready" && state.acting !== null
        ? { ...state, acting: null, actionError: event.error }
        : state;
  }
}
