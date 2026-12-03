import { describe, expect, it } from "vitest";
import type { ProblemSummary, TodayQueue } from "../../lib/api";
import { initialTodayState, keyToEvent, todayReducer } from "./todayMachine";

const problem: ProblemSummary = {
  id: 9,
  judge: "codeforces",
  externalId: "1950/C",
  name: "Clock Conversion",
  url: null,
  rating: 800,
  status: "broken",
  everRepaired: false,
  submissions: 2,
  lastSubmittedAt: null,
  dueAt: "2026-11-30T00:00:00.000Z",
  reviewStep: 1,
  topics: [],
};

const queue: TodayQueue = {
  items: [problem],
  more: 0,
  doneToday: 0,
  dailyCap: 3,
  suggestions: [],
  catalogueFetchedAt: null,
};

const ready = todayReducer(initialTodayState, { type: "loaded", queue });

describe("todayReducer", () => {
  it("loads the queue and keeps it while reloading", () => {
    expect(ready.load).toBe("ready");
    const reloading = todayReducer(ready, { type: "load" });
    expect(reloading.load).toBe("loading");
    expect(reloading.queue).toBe(queue);
  });

  it("acts on one problem at a time, then reloads with a notice", () => {
    const acting = todayReducer(ready, {
      type: "actRequested",
      problem,
      action: "snooze",
    });
    expect(acting.acting?.action).toBe("snooze");
    expect(
      todayReducer(acting, { type: "actRequested", problem, action: "skip" }),
    ).toBe(acting);
    expect(todayReducer(acting, { type: "load" })).toBe(acting);

    const done = todayReducer(acting, { type: "acted" });
    expect(done.acting).toBeNull();
    expect(done.load).toBe("loading");
    expect(done.notice).toBe("Snoozed Clock Conversion until tomorrow");
  });

  it("keeps the queue and shows the error when an action fails", () => {
    const acting = todayReducer(ready, {
      type: "actRequested",
      problem,
      action: "solved",
    });
    const failed = todayReducer(acting, {
      type: "actFailed",
      error: { kind: "notFound", message: "not found" },
    });
    expect(failed.load).toBe("ready");
    expect(failed.queue).toBe(queue);
    expect(failed.error?.message).toBe("not found");
  });

  it("records a load failure", () => {
    const failed = todayReducer(initialTodayState, {
      type: "loadFailed",
      error: { kind: "database", message: "locked" },
    });
    expect(failed.load).toBe("failed");
    expect(todayReducer(failed, { type: "load" }).load).toBe("loading");
  });

  describe("selection", () => {
    const second = { ...problem, id: 10, name: "Other" };
    const two = { ...queue, items: [problem, second] };
    const loaded = todayReducer(initialTodayState, {
      type: "loaded",
      queue: two,
    });

    it("selects the first item on load", () => {
      expect(loaded.selected).toBe(0);
    });

    it("moves with J and K and stops at the ends", () => {
      const down = todayReducer(loaded, { type: "selectMoved", delta: 1 });
      expect(down.selected).toBe(1);
      expect(todayReducer(down, { type: "selectMoved", delta: 1 })).toBe(down);
      const up = todayReducer(down, { type: "selectMoved", delta: -1 });
      expect(up.selected).toBe(0);
      expect(todayReducer(up, { type: "selectMoved", delta: -1 })).toBe(up);
    });

    it("clamps when the queue reloads shorter", () => {
      const down = todayReducer(loaded, { type: "selectMoved", delta: 1 });
      const reloading = todayReducer(down, { type: "load" });
      const shorter = todayReducer(reloading, { type: "loaded", queue });
      expect(shorter.selected).toBe(0);
      const empty = todayReducer(todayReducer(down, { type: "load" }), {
        type: "loaded",
        queue: { ...queue, items: [] },
      });
      expect(empty.selected).toBe(0);
    });
  });
});

const press = (key: string, mods: Partial<Record<string, boolean>> = {}) =>
  keyToEvent({
    key,
    ctrlKey: false,
    altKey: false,
    metaKey: false,
    shiftKey: false,
    ...mods,
  });

describe("keyToEvent", () => {
  it("maps J and K to selection moves", () => {
    expect(press("j")).toEqual({ type: "selectMoved", delta: 1 });
    expect(press("k")).toEqual({ type: "selectMoved", delta: -1 });
  });

  it("maps 1 to 4 to actions on the selected item", () => {
    expect(press("1")).toEqual({ type: "actOnSelected", action: "solved" });
    expect(press("2")).toEqual({ type: "actOnSelected", action: "failed" });
    expect(press("3")).toEqual({ type: "actOnSelected", action: "skip" });
    expect(press("4")).toEqual({ type: "actOnSelected", action: "snooze" });
  });

  it("ignores other keys and any modifier, Shift included", () => {
    expect(press("5")).toBeNull();
    for (const mod of ["ctrlKey", "altKey", "metaKey", "shiftKey"]) {
      expect(press("1", { [mod]: true })).toBeNull();
      expect(press("j", { [mod]: true })).toBeNull();
    }
  });
});

describe("actOnSelected", () => {
  const two = {
    ...queue,
    items: [problem, { ...problem, id: 10, name: "Second" }],
  };
  const loaded = todayReducer(initialTodayState, {
    type: "loaded",
    queue: two,
  });

  it("acts on the item selected at the time of the key", () => {
    let state = todayReducer(loaded, { type: "selectMoved", delta: 1 });
    state = todayReducer(state, { type: "actOnSelected", action: "failed" });
    expect(state.acting).toEqual({ problem: two.items[1], action: "failed" });
  });

  it("ignores keys while acting or without items", () => {
    const acting = todayReducer(loaded, {
      type: "actOnSelected",
      action: "solved",
    });
    expect(
      todayReducer(acting, { type: "actOnSelected", action: "skip" }),
    ).toBe(acting);
    expect(
      todayReducer(initialTodayState, {
        type: "actOnSelected",
        action: "solved",
      }),
    ).toBe(initialTodayState);
  });

  it("starts one suggestion at a time and never selects it with J/K", () => {
    const suggestion = {
      judge: "codeforces",
      externalId: "9/A",
      name: "Watermelon",
      rating: 800,
      solvedCount: 5,
      url: "https://codeforces.com/problemset/problem/9/A",
      started: false,
    };
    const withSuggestion = todayReducer(initialTodayState, {
      type: "loaded",
      queue: { ...queue, suggestions: [suggestion, suggestion] },
    });

    const moved = todayReducer(withSuggestion, {
      type: "selectMoved",
      delta: 1,
    });
    expect(moved.selected).toBe(0);

    const starting = todayReducer(withSuggestion, {
      type: "startRequested",
      suggestion,
    });
    expect(starting.starting).toBe(suggestion);
    expect(todayReducer(starting, { type: "startRequested", suggestion })).toBe(
      starting,
    );
    expect(todayReducer(starting, { type: "started" }).starting).toBeNull();
    const failed = todayReducer(starting, {
      type: "startFailed",
      error: { kind: "unknown", message: "no browser" },
    });
    expect(failed.starting).toBeNull();
    expect(failed.error?.message).toBe("no browser");
  });
});
