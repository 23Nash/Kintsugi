import { describe, expect, it } from "vitest";
import { initialNavState, navReducer } from "./navMachine";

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
});
