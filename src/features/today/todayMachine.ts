// Pure state machine for the Today queue. No React, no I/O.
import type {
  ApiError,
  OwnerAction,
  ProblemSummary,
  Suggestion,
  TodayQueue,
} from "../../lib/api";

export type Acting = { problem: ProblemSummary; action: OwnerAction };

export type TodayState = {
  load: "loading" | "ready" | "failed";
  /** Kept while reloading, so the list doesn't flash. */
  queue: TodayQueue | null;
  acting: Acting | null;
  /** A suggestion whose problem page is being opened. */
  starting: Suggestion | null;
  error: ApiError | null;
  /** What the last action did, announced to screen readers. */
  notice: string | null;
  /** Index into the queue of the item the keyboard acts on. */
  selected: number;
};

export type TodayEvent =
  | { type: "load" }
  | { type: "loaded"; queue: TodayQueue }
  | { type: "loadFailed"; error: ApiError }
  | { type: "actRequested"; problem: ProblemSummary; action: OwnerAction }
  | { type: "selectMoved"; delta: 1 | -1 }
  | { type: "actOnSelected"; action: OwnerAction }
  | { type: "acted" }
  | { type: "actFailed"; error: ApiError }
  | { type: "startRequested"; suggestion: Suggestion }
  | { type: "started" }
  | { type: "startFailed"; error: ApiError };

export const initialTodayState: TodayState = {
  load: "loading",
  queue: null,
  acting: null,
  starting: null,
  error: null,
  notice: null,
  selected: 0,
};

const KEY_ACTIONS: Record<string, OwnerAction> = {
  "1": "solved",
  "2": "failed",
  "3": "skip",
  "4": "snooze",
};

export type KeyInput = {
  key: string;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
};

/** Maps a key press to a Today event, or null when the key means nothing here. */
export function keyToEvent(input: KeyInput): TodayEvent | null {
  if (input.ctrlKey || input.altKey || input.metaKey || input.shiftKey)
    return null;
  const key = input.key.toLowerCase();
  if (key === "j") return { type: "selectMoved", delta: 1 };
  if (key === "k") return { type: "selectMoved", delta: -1 };
  const action = KEY_ACTIONS[input.key];
  return action ? { type: "actOnSelected", action } : null;
}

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
    case "editorial":
      return `Recorded that you read the editorial for ${problem.name}`;
  }
}

function clamp(index: number, length: number): number {
  return Math.max(0, Math.min(index, length - 1));
}

export function todayReducer(state: TodayState, event: TodayEvent): TodayState {
  switch (event.type) {
    case "load":
      return state.acting ? state : { ...state, load: "loading" };
    case "loaded":
      return state.load === "loading"
        ? {
            ...state,
            load: "ready",
            queue: event.queue,
            error: null,
            selected: clamp(state.selected, event.queue.items.length),
          }
        : state;
    case "loadFailed":
      return state.load === "loading"
        ? { ...state, load: "failed", error: event.error }
        : state;
    case "selectMoved": {
      const next = clamp(
        state.selected + event.delta,
        state.queue?.items.length ?? 0,
      );
      return next === state.selected ? state : { ...state, selected: next };
    }
    case "actOnSelected": {
      const problem = state.queue?.items[state.selected];
      if (!problem) return state;
      return todayReducer(state, {
        type: "actRequested",
        problem,
        action: event.action,
      });
    }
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
    case "startRequested":
      return state.starting
        ? state
        : { ...state, starting: event.suggestion, error: null };
    case "started":
      return { ...state, starting: null };
    case "startFailed":
      return { ...state, starting: null, error: event.error };
  }
}
