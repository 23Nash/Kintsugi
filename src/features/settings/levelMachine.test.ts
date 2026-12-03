import { describe, expect, it } from "vitest";
import type { Settings } from "../../lib/api";
import {
  initialLevelState,
  isLevelDirty,
  levelReducer,
  type LevelReady,
  type LevelState,
} from "./levelMachine";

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

function ready(over: Partial<Settings> = {}): LevelReady {
  return levelReducer(initialLevelState, {
    type: "loaded",
    settings: { ...settings, ...over },
    inferred: 1340,
  }) as LevelReady;
}

function typed(draft: string, state: LevelState = ready()): LevelState {
  return levelReducer(state, { type: "draftChanged", draft });
}

describe("levelReducer", () => {
  it("refreshes the worked-out level without touching the draft", () => {
    const edited = typed("1500");
    const next = levelReducer(edited, {
      type: "inferredRefreshed",
      inferred: 1400,
    });
    expect(next).toMatchObject({ inferred: 1400, draft: "1500" });
  });

  it("starts with an empty field when nothing is overridden", () => {
    expect(ready()).toMatchObject({ draft: "", inferred: 1340 });
  });

  it("fills the field with the stored override", () => {
    expect(ready({ levelOverride: 1450 }).draft).toBe("1450");
  });

  it("saves the typed whole number", () => {
    const state = levelReducer(typed(" 1450 "), { type: "saveRequested" });
    expect(state).toMatchObject({ saving: { level: 1450 }, error: null });
  });

  it("clears the override when the field is emptied", () => {
    const start = ready({ levelOverride: 1450 });
    const state = levelReducer(typed("", start), { type: "saveRequested" });
    expect(state).toMatchObject({ saving: { level: null } });
  });

  it("sends out-of-range values to the backend to judge", () => {
    expect(
      levelReducer(typed("4001"), { type: "saveRequested" }),
    ).toMatchObject({ saving: { level: 4001 } });
  });

  it("rejects fractional or non-numeric text on the field without saving", () => {
    for (const draft of ["14.5", "abc"]) {
      const state = levelReducer(typed(draft), { type: "saveRequested" });
      expect(state).toMatchObject({
        saving: null,
        error: { kind: "validation", field: "levelOverride" },
      });
    }
  });

  it("ignores a second save while one is running", () => {
    const saving = levelReducer(typed("1450"), { type: "saveRequested" });
    expect(levelReducer(saving, { type: "saveRequested" })).toBe(saving);
  });

  it("is dirty only when the draft differs from the stored value", () => {
    expect(isLevelDirty(ready())).toBe(false);
    expect(isLevelDirty(typed("1450") as LevelReady)).toBe(true);
    expect(isLevelDirty(ready({ levelOverride: 1450 }))).toBe(false);
  });

  it("takes the saved settings and keeps a failure editable", () => {
    const saving = levelReducer(typed("1450"), { type: "saveRequested" });
    const failed = levelReducer(saving, {
      type: "saveFailed",
      error: { kind: "validation", message: "no", field: "levelOverride" },
    });
    expect(failed).toMatchObject({ saving: null, draft: "1450" });
    const saved = levelReducer(saving, {
      type: "saved",
      settings: { ...settings, levelOverride: 1450 },
      inferred: 1340,
    });
    expect(saved).toMatchObject({ draft: "1450", saving: null, error: null });
  });

  it("fails when the load fails", () => {
    const state = levelReducer(initialLevelState, {
      type: "loadFailed",
      error: { kind: "unknown", message: "boom" },
    });
    expect(state.status).toBe("failed");
  });
});
