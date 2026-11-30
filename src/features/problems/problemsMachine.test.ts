import { describe, expect, it } from "vitest";
import { initialProblemsState, problemsReducer } from "./problemsMachine";

describe("problemsReducer", () => {
  it("loads, fails, and reloads", () => {
    const ready = problemsReducer(initialProblemsState, {
      type: "loaded",
      problems: [],
    });
    expect(ready).toEqual({ status: "ready", problems: [] });
    expect(problemsReducer(ready, { type: "load" })).toEqual({
      status: "loading",
    });
    const failed = problemsReducer(initialProblemsState, {
      type: "failed",
      error: { kind: "database", message: "x" },
    });
    expect(failed.status).toBe("failed");
    expect(problemsReducer(failed, { type: "load" }).status).toBe("loading");
  });

  it("ignores results that arrive when not loading", () => {
    const ready = problemsReducer(initialProblemsState, {
      type: "loaded",
      problems: [],
    });
    expect(
      problemsReducer(ready, {
        type: "failed",
        error: { kind: "database", message: "late" },
      }),
    ).toBe(ready);
  });
});
