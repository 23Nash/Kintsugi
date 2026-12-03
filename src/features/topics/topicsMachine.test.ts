import { describe, expect, it } from "vitest";
import type { TopicReport, TopicRow } from "../../lib/api";
import {
  describeTopic,
  initialTopicsState,
  topicsReducer,
} from "./topicsMachine";

const row: TopicRow = {
  topic: "dp",
  level: 1412.4,
  se: 118.6,
  n: 4,
  nEff: 3.5,
  gap: 90,
  weak: true,
  enoughData: true,
};

const report: TopicReport = {
  level: 1500,
  levelSource: "inferred",
  inferredLevel: 1500,
  topics: [row],
  bands: [],
  comfortCeiling: null,
  practiceNext: [],
  leftOut: { unrated: 0, notInCatalogue: 0, otherJudge: 0 },
  unmappedTags: 0,
  catalogueFetchedAt: "2026-12-01T10:00:00.000Z",
};

describe("topicsReducer", () => {
  it("starts loading", () => {
    expect(initialTopicsState).toEqual({ status: "loading" });
  });

  it("shows the topics once loaded", () => {
    expect(
      topicsReducer(initialTopicsState, { type: "loaded", report }),
    ).toEqual({ status: "loaded", report, starting: null, startError: null });
  });

  it("asks for a sync when the catalogue was never fetched", () => {
    const never = { ...report, catalogueFetchedAt: null };
    expect(
      topicsReducer(initialTopicsState, { type: "loaded", report: never }),
    ).toEqual({ status: "empty", reason: "syncFirst", report: never });
  });

  it("is empty when there are no rated attempts", () => {
    const none = { ...report, topics: [] };
    expect(
      topicsReducer(initialTopicsState, { type: "loaded", report: none }),
    ).toEqual({ status: "empty", reason: "noAttempts", report: none });
  });

  it("still shows bands when every tag was dropped or unmapped", () => {
    const band = {
      low: 800,
      high: 999,
      n: 1,
      clean: 1,
      cleanRate: 1,
      lowerBound: 0.2,
    };
    const bandsOnly = { ...report, topics: [], bands: [band] };
    expect(
      topicsReducer(initialTopicsState, { type: "loaded", report: bandsOnly }),
    ).toMatchObject({ status: "loaded" });
  });

  it("fails with the error", () => {
    const error = { kind: "internal", message: "boom" } as const;
    expect(
      topicsReducer(initialTopicsState, { type: "loadFailed", error }),
    ).toEqual({ status: "error", error });
  });

  it("reloads from any state and ignores a stale result", () => {
    const loaded = topicsReducer(initialTopicsState, {
      type: "loaded",
      report,
    });
    expect(topicsReducer(loaded, { type: "load" })).toEqual({
      status: "loading",
    });
    expect(topicsReducer(loaded, { type: "loaded", report })).toBe(loaded);
  });
});

describe("starting a practice problem", () => {
  const suggestion = {
    judge: "codeforces",
    externalId: "4/A",
    name: "Watermelon",
    rating: 1300,
    solvedCount: 1,
    url: "u",
    started: false,
  };
  const loaded = topicsReducer(initialTopicsState, { type: "loaded", report });

  it("tracks the start and clears it when done", () => {
    const starting = topicsReducer(loaded, {
      type: "startRequested",
      suggestion,
    });
    expect(starting).toMatchObject({ status: "loaded", starting: suggestion });
    expect(topicsReducer(starting, { type: "started" })).toMatchObject({
      starting: null,
    });
  });

  it("ignores a second start while one is open", () => {
    const starting = topicsReducer(loaded, {
      type: "startRequested",
      suggestion,
    });
    expect(
      topicsReducer(starting, {
        type: "startRequested",
        suggestion: { ...suggestion, externalId: "5/B" },
      }),
    ).toBe(starting);
  });

  it("keeps the error when the start fails", () => {
    const error = { kind: "internal", message: "boom" } as const;
    const starting = topicsReducer(loaded, {
      type: "startRequested",
      suggestion,
    });
    expect(
      topicsReducer(starting, { type: "startFailed", error }),
    ).toMatchObject({ starting: null, startError: error });
  });
});

describe("describeTopic", () => {
  it("spells out the numbers and the marker", () => {
    expect(describeTopic(row)).toBe(
      "dp: level 1412, plus or minus 119, 4 problems, weak topic",
    );
    expect(
      describeTopic({ ...row, n: 1, enoughData: false, weak: false }),
    ).toBe("dp: level 1412, plus or minus 119, 1 problem, not enough data");
    expect(describeTopic({ ...row, weak: false })).toBe(
      "dp: level 1412, plus or minus 119, 4 problems",
    );
  });
});
