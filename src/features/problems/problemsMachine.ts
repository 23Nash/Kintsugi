// Pure state machine for the Problems list. No React, no I/O.
import type { ApiError, ProblemSummary } from "../../lib/api";

export type ProblemsState =
  | { status: "loading" }
  | { status: "ready"; problems: ProblemSummary[] }
  | { status: "failed"; error: ApiError };

export type ProblemsEvent =
  | { type: "load" }
  | { type: "loaded"; problems: ProblemSummary[] }
  | { type: "failed"; error: ApiError };

export const initialProblemsState: ProblemsState = { status: "loading" };

export function problemsReducer(
  state: ProblemsState,
  event: ProblemsEvent,
): ProblemsState {
  if (state.status === "loading") {
    if (event.type === "loaded")
      return { status: "ready", problems: event.problems };
    if (event.type === "failed")
      return { status: "failed", error: event.error };
    return state;
  }
  return event.type === "load" ? { status: "loading" } : state;
}
