import { describe, expect, it } from "vitest";
import type { Settings } from "../../lib/api";
import { capReducer, initialCapState, type CapState } from "./capMachine";

const settings: Settings = {
  dailyCap: 3,
  struggleThreshold: 2,
  sessionGapSecs: 14400,
  trackFailuresSince: null,
  effectiveTrackFailuresSince: null,
  solutionsRoot: null,
  listenerPort: 1327,
  levelOverride: null,
};

function ready(): CapState {
  return capReducer(initialCapState, { type: "loaded", settings });
}

function typed(draft: string): CapState {
  return capReducer(ready(), { type: "draftChanged", draft });
}

describe("capReducer", () => {
  it("fills the field with the stored cap", () => {
    expect(ready()).toMatchObject({ status: "ready", draft: "3" });
  });

  it("saves the typed whole number", () => {
    const state = capReducer(typed(" 12 "), { type: "saveRequested" });
    expect(state).toMatchObject({ saving: 12, error: null });
  });

  it("sends out-of-range values to the backend to judge", () => {
    expect(capReducer(typed("25"), { type: "saveRequested" })).toMatchObject({
      saving: 25,
    });
  });

  it("rejects empty or fractional text on the field without saving", () => {
    for (const draft of ["", "2.5", "abc"]) {
      const state = capReducer(typed(draft), { type: "saveRequested" });
      expect(state).toMatchObject({
        saving: null,
        error: { field: "dailyCap" },
      });
    }
  });

  it("keeps the draft and shows the backend error when saving fails", () => {
    const error = {
      kind: "validation" as const,
      message: "cap must be 1 to 20",
      field: "dailyCap",
    };
    let state = capReducer(typed("25"), { type: "saveRequested" });
    state = capReducer(state, { type: "saveFailed", error });
    expect(state).toMatchObject({ draft: "25", saving: null, error });
  });

  it("takes the saved settings", () => {
    const next = { ...settings, dailyCap: 7 };
    const state = capReducer(typed("7"), { type: "saved", settings: next });
    expect(state).toMatchObject({ draft: "7", saving: null, error: null });
  });
});
