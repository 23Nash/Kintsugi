// Pure navigation state for the app shell. No React, no I/O.

export type Screen = "today" | "problems" | "settings";

export const SCREENS: { screen: Screen; label: string }[] = [
  { screen: "today", label: "Today" },
  { screen: "problems", label: "Problems" },
  { screen: "settings", label: "Settings" },
];

export type NavState = { screen: Screen };

export type NavEvent = { type: "navigate"; screen: Screen };

export const initialNavState: NavState = { screen: "today" };

export function navReducer(state: NavState, event: NavEvent): NavState {
  return event.screen === state.screen ? state : { screen: event.screen };
}
