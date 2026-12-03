import { describe, expect, it } from "vitest";
import type { PracticeStatus, Settings } from "../../lib/api";
import {
  initialPracticeSettingsState,
  parsePort,
  practiceSettingsReducer,
  type PracticeSettingsReady,
  type PracticeSettingsState,
} from "./practiceSettingsMachine";

function settings(partial: Partial<Settings> = {}): Settings {
  return {
    dailyCap: 3,
    struggleThreshold: 2,
    sessionGapSecs: 14400,
    trackFailuresSince: null,
    effectiveTrackFailuresSince: null,
    solutionsRoot: null,
    listenerPort: 1327,
    levelOverride: null,
    ...partial,
  };
}

const practice: PracticeStatus = {
  listener: { state: "listening", port: 1327 },
  solutionsRoot: "C:\\Users\\me\\Documents\\Kintsugi Solutions",
  zed: { found: true, path: "C:\\Zed\\zed.exe" },
  jdk: { found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" },
};

function ready(): PracticeSettingsReady {
  const state = practiceSettingsReducer(initialPracticeSettingsState, {
    type: "loaded",
    settings: settings(),
    practice,
  });
  if (state.status !== "ready") throw new Error("not ready");
  return state;
}

function reduce(
  state: PracticeSettingsState,
  ...events: Parameters<typeof practiceSettingsReducer>[1][]
) {
  return events.reduce(practiceSettingsReducer, state);
}

describe("parsePort", () => {
  it("accepts 1024 to 65535 only", () => {
    expect(parsePort("1327")).toBe(1327);
    expect(parsePort(" 1024 ")).toBe(1024);
    expect(parsePort("65535")).toBe(65535);
    for (const bad of ["1023", "65536", "", "13x7", "1.5", "-1", "0"]) {
      expect(parsePort(bad)).toBeNull();
    }
  });
});

describe("practiceSettingsReducer", () => {
  it("loads the root and port into the fields", () => {
    const state = ready();
    expect(state.rootDraft).toBe("");
    expect(state.portDraft).toBe("1327");
  });

  it("saves a valid port", () => {
    const next = reduce(
      ready(),
      { type: "portDraftChanged", draft: "1400" },
      { type: "savePortRequested" },
    );
    expect(next).toMatchObject({ saving: { field: "port", port: 1400 } });
  });

  it("rejects an invalid port without a request", () => {
    for (const draft of ["80", "70000", "abc"]) {
      const next = reduce(
        ready(),
        { type: "portDraftChanged", draft },
        { type: "savePortRequested" },
      );
      expect(next).toMatchObject({
        saving: null,
        error: { field: "port" },
      });
    }
  });

  it("does not save an untouched port", () => {
    const state = ready();
    expect(practiceSettingsReducer(state, { type: "savePortRequested" })).toBe(
      state,
    );
  });

  it("saves a trimmed root, and restores the default with reset", () => {
    const edited = reduce(
      ready(),
      { type: "rootDraftChanged", draft: "  D:\\Code  " },
      { type: "saveRootRequested" },
    );
    expect(edited).toMatchObject({
      saving: { field: "root", path: "D:\\Code" },
    });
    const reset = practiceSettingsReducer(ready(), {
      type: "resetRootRequested",
    });
    expect(reset).toMatchObject({ saving: { field: "root", path: null } });
  });

  it("takes the saved settings and status", () => {
    const saved = reduce(
      ready(),
      { type: "portDraftChanged", draft: "1400" },
      { type: "savePortRequested" },
      {
        type: "saved",
        settings: settings({ listenerPort: 1400 }),
        practice: { ...practice, listener: { state: "portInUse", port: 1400 } },
      },
    );
    expect(saved).toMatchObject({
      saving: null,
      portDraft: "1400",
      practice: { listener: { state: "portInUse", port: 1400 } },
    });
  });

  it("puts a validation error on its field", () => {
    const failed = reduce(
      ready(),
      { type: "rootDraftChanged", draft: "relative" },
      { type: "saveRootRequested" },
      {
        type: "saveFailed",
        error: {
          kind: "validation",
          message: "must be a full path",
          field: "solutionsRoot",
        },
      },
    );
    expect(failed).toMatchObject({
      saving: null,
      error: { field: "root", message: "must be a full path" },
    });
  });
});
