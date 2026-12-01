// Pure state machine for the Today queue. No React, no I/O.
import type {
  ApiError,
  OwnerAction,
  ProblemSummary,
  TodayQueue,
} from "../../lib/api";

export type Acting = { problem: ProblemSummary; action: OwnerAction };

export type TodayState = {
  load: "loading" | "ready" | "failed";
  /** Kept while reloading, so the list doesn't flash. */
  queue: TodayQueue | null;
  acting: Acting | null;
  error: ApiError | null;
  /** What the last action did, announced to screen readers. */
  notice: string | null;
};

export type TodayEvent =
  | { type: "load" }
  | { type: "loaded"; queue: TodayQueue }
  | { type: "loadFailed"; error: ApiError }
  | { type: "actRequested"; problem: ProblemSummary; action: OwnerAction }
  | { type: "acted" }
  | { type: "actFailed"; error: ApiError };

export const initialTodayState: TodayState = {
  load: "loading",
  queue: null,
  acting: null,
  error: null,
  notice: null,
};

export function noticeFor({ problem, action }: Acting): string {
  switch (action) {
    case "solved":
      return `Marked ${problem.name} solved`;
    case "failed":
      return `Marked ${problem.name} failed; it comes back in 3 days`;
    case "skip":
      return `Skipped ${problem.name}; it won't be reviewed again`;
    case "snooze":
      return `Snoozed ${problem.name} until tomorrow`;
    case "unskip":
      return `${problem.name} is back in reviews`;
  }
}

export function todayReducer(state: TodayState, event: TodayEvent): TodayState {
  switch (event.type) {
    case "load":
      return state.acting ? state : { ...state, load: "loading" };
    case "loaded":
      return state.load === "loading"
        ? { ...state, load: "ready", queue: event.queue, error: null }
        : state;
    case "loadFailed":
      return state.load === "loading"
        ? { ...state, load: "failed", error: event.error }
        : state;
    case "actRequested":
      if (state.load !== "ready" || state.acting) return state;
      return {
        ...state,
        acting: { problem: event.problem, action: event.action },
        error: null,
        notice: null,
      };
    case "acted":
      if (!state.acting) return state;
      return {
        ...state,
        acting: null,
        notice: noticeFor(state.acting),
        load: "loading",
      };
    case "actFailed":
      return { ...state, acting: null, error: event.error };
  }
}
