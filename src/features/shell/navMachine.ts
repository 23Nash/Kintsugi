// Pure navigation state for the app shell. No React, no I/O.

/** A sidebar section. */
export type Screen = "today" | "practice" | "problems" | "topics" | "settings";

export const SCREENS: { screen: Screen; label: string }[] = [
  { screen: "today", label: "Today" },
  { screen: "practice", label: "Practice" },
  { screen: "problems", label: "Problems" },
  { screen: "topics", label: "Topics" },
  { screen: "settings", label: "Settings" },
];

/** `topic` is set when Problems was opened from a Topics row. */
export type NavState =
  { screen: Screen; topic?: string } | { screen: "problem"; problemId: number };

export type NavEvent =
  | { type: "navigate"; screen: Screen }
  | { type: "openProblem"; problemId: number }
  | { type: "openTopic"; topic: string }
  | { type: "back" };

export const initialNavState: NavState = { screen: "today" };

/** The sidebar section a screen belongs to. */
export function sectionOf(state: NavState): Screen {
  return state.screen === "problem" ? "problems" : state.screen;
}

export function navReducer(state: NavState, event: NavEvent): NavState {
  switch (event.type) {
    case "navigate":
      return event.screen === state.screen ? state : { screen: event.screen };
    case "openProblem":
      return { screen: "problem", problemId: event.problemId };
    case "openTopic":
      return { screen: "problems", topic: event.topic };
    case "back":
      return state.screen === "problem" ? { screen: "problems" } : state;
  }
}
