import { describe, expect, it } from "vitest";
import type { Settings } from "../../lib/api";
import {
  initialTrackingState,
  isDirty,
  trackingReducer,
  type TrackingReady,
  type TrackingState,
} from "./trackingMachine";

const settings: Settings = {
  dailyCap: 3,
  struggleThreshold: 2,
  sessionGapSecs: 14400,
  trackFailuresSince: null,
  effectiveTrackFailuresSince: "2026-12-01T00:00:00.000Z",
  solutionsRoot: null,
  listenerPort: 1327,
  levelOverride: null,
};

function ready(): TrackingState {
  return trackingReducer(initialTrackingState, { type: "loaded", settings });
}

describe("trackingReducer", () => {
  it("fills the field with the effective date", () => {
    expect(ready()).toMatchObject({ status: "ready", draft: "2026-12-01" });
  });

  it("leaves the field empty when there is no cutoff", () => {
    const state = trackingReducer(initialTrackingState, {
      type: "loaded",
      settings: { ...settings, effectiveTrackFailuresSince: null },
    });
    expect(state).toMatchObject({ draft: "" });
  });

  it("saves the typed date, and an empty field as the default", () => {
    let state = trackingReducer(ready(), {
      type: "draftChanged",
      draft: "2026-06-15",
    });
    state = trackingReducer(state, { type: "saveRequested" });
    expect(state).toMatchObject({ saving: { date: "2026-06-15" } });

    state = trackingReducer(ready(), { type: "draftChanged", draft: " " });
    state = trackingReducer(state, { type: "saveRequested" });
    expect(state).toMatchObject({ saving: { date: null } });
  });

  it("does not save an untouched field, so the default is not pinned", () => {
    const state = ready();
    expect(trackingReducer(state, { type: "saveRequested" })).toBe(state);
    expect(isDirty(state as TrackingReady)).toBe(false);
    const edited = trackingReducer(state, {
      type: "draftChanged",
      draft: "2026-06-15",
    });
    expect(isDirty(edited as TrackingReady)).toBe(true);
  });

  it("resets to the default", () => {
    const state = trackingReducer(ready(), { type: "resetRequested" });
    expect(state).toMatchObject({ saving: { date: null } });
  });

  it("keeps the draft and shows the error when saving fails", () => {
    let state = trackingReducer(ready(), {
      type: "draftChanged",
      draft: "nope",
    });
    state = trackingReducer(state, { type: "saveRequested" });
    const error = {
      kind: "validation" as const,
      message: "bad date",
      field: "trackFailuresSince",
    };
    state = trackingReducer(state, { type: "saveFailed", error });
    expect(state).toMatchObject({ draft: "nope", saving: null, error });
  });

  it("takes the saved settings", () => {
    const next = {
      ...settings,
      trackFailuresSince: "2026-06-15T00:00:00.000Z",
      effectiveTrackFailuresSince: "2026-06-15T00:00:00.000Z",
      solutionsRoot: null,
      listenerPort: 1327,
      levelOverride: null,
    };
    const state = trackingReducer(ready(), { type: "saved", settings: next });
    expect(state).toMatchObject({ draft: "2026-06-15", saving: null });
  });
});
