import { describe, expect, it } from "vitest";
import { SCREENS, initialNavState, navReducer, sectionOf } from "./navMachine";

describe("navReducer", () => {
  it("starts on Today and moves between screens", () => {
    expect(initialNavState.screen).toBe("today");
    const problems = navReducer(initialNavState, {
      type: "navigate",
      screen: "problems",
    });
    expect(problems.screen).toBe("problems");
    expect(navReducer(problems, { type: "navigate", screen: "problems" })).toBe(
      problems,
    );
  });

  it("lists Practice right after Today", () => {
    expect(SCREENS.map((s) => s.screen)).toEqual([
      "today",
      "practice",
      "problems",
      "topics",
      "settings",
    ]);
    const practice = navReducer(initialNavState, {
      type: "navigate",
      screen: "practice",
    });
    expect(sectionOf(practice)).toBe("practice");
  });

  it("opens a problem and goes Back to Problems", () => {
    const open = navReducer(initialNavState, {
      type: "openProblem",
      problemId: 42,
    });
    expect(open).toEqual({ screen: "problem", problemId: 42 });
    expect(sectionOf(open)).toBe("problems");
    expect(navReducer(open, { type: "back" })).toEqual({ screen: "problems" });
  });

  it("leaves a problem through the sidebar, and ignores Back elsewhere", () => {
    const open = navReducer(initialNavState, {
      type: "openProblem",
      problemId: 1,
    });
    expect(navReducer(open, { type: "navigate", screen: "today" })).toEqual({
      screen: "today",
    });
    expect(navReducer(initialNavState, { type: "back" })).toBe(initialNavState);
  });
});
