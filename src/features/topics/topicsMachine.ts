// Pure state machine for the Topics screen. No React, no I/O.
import type { ApiError, Suggestion, TopicReport } from "../../lib/api";

export type TopicsState =
  | { status: "loading" }
  | {
      status: "loaded";
      report: TopicReport;
      /** A practice problem whose page is being opened. */
      starting: Suggestion | null;
      startError: ApiError | null;
    }
  /** Nothing to show: the catalogue was never fetched, or no rated first attempts. */
  | { status: "empty"; reason: "syncFirst" | "noAttempts"; report: TopicReport }
  | { status: "error"; error: ApiError };

export type TopicsEvent =
  | { type: "load" }
  | { type: "loaded"; report: TopicReport }
  | { type: "loadFailed"; error: ApiError }
  | { type: "startRequested"; suggestion: Suggestion }
  | { type: "started" }
  | { type: "startFailed"; error: ApiError };

export const initialTopicsState: TopicsState = { status: "loading" };

export function topicsReducer(
  state: TopicsState,
  event: TopicsEvent,
): TopicsState {
  switch (event.type) {
    case "load":
      return state.status === "loading" ? state : { status: "loading" };
    case "loaded": {
      if (state.status !== "loading") return state;
      const { report } = event;
      if (report.catalogueFetchedAt === null)
        return { status: "empty", reason: "syncFirst", report };
      // Bands exist whenever a rated first attempt does, even if every tag
      // on it was dropped or unmapped.
      if (report.topics.length === 0 && report.bands.length === 0)
        return { status: "empty", reason: "noAttempts", report };
      return { status: "loaded", report, starting: null, startError: null };
    }
    case "loadFailed":
      return state.status === "loading"
        ? { status: "error", error: event.error }
        : state;
    case "startRequested":
      return state.status === "loaded" && !state.starting
        ? { ...state, starting: event.suggestion, startError: null }
        : state;
    case "started":
      return state.status === "loaded" ? { ...state, starting: null } : state;
    case "startFailed":
      return state.status === "loaded"
        ? { ...state, starting: null, startError: event.error }
        : state;
  }
}

/** The text a screen reader gets for one topic row. */
export function describeTopic(row: {
  topic: string;
  level: number;
  se: number;
  n: number;
  weak: boolean;
  enoughData: boolean;
}): string {
  const problems = `${row.n} ${row.n === 1 ? "problem" : "problems"}`;
  const marker = !row.enoughData
    ? "not enough data"
    : row.weak
      ? "weak topic"
      : "";
  return [
    `${row.topic}: level ${Math.round(row.level)}, plus or minus ${Math.round(row.se)}`,
    problems,
    marker,
  ]
    .filter(Boolean)
    .join(", ");
}
