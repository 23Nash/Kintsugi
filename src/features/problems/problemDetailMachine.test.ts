import { describe, expect, it } from "vitest";
import type { ProblemDetail } from "../../lib/api";
import {
  detailReducer,
  initialDetailState,
  type DetailState,
} from "./problemDetailMachine";

const detail = {
  problem: { id: 1 },
  submissions: [],
  actions: [],
  folder: null,
} as unknown as ProblemDetail;

const ready: DetailState = {
  status: "ready",
  detail,
  acting: null,
  confirmingEditorial: false,
  openingZed: false,
  openingJudge: false,
  notice: null,
  actionError: null,
};

describe("detailReducer", () => {
  it("loads into ready", () => {
    expect(
      detailReducer(initialDetailState, { type: "loaded", detail }),
    ).toEqual(ready);
  });

  it("maps a notFound error to notFound and others to failed", () => {
    expect(
      detailReducer(initialDetailState, {
        type: "loadFailed",
        error: { kind: "notFound", message: "x" },
      }),
    ).toEqual({ status: "notFound" });
    expect(
      detailReducer(initialDetailState, {
        type: "loadFailed",
        error: { kind: "database", message: "x" },
      }).status,
    ).toBe("failed");
  });

  it("opens Zed only when the problem has a folder, and keeps the error", () => {
    expect(detailReducer(ready, { type: "zedRequested" })).toBe(ready);

    const withFolder: DetailState = {
      ...ready,
      detail: { ...detail, folder: { id: 4 } } as unknown as ProblemDetail,
    };
    const opening = detailReducer(withFolder, { type: "zedRequested" });
    expect(opening).toEqual({ ...withFolder, openingZed: true });
    expect(detailReducer(opening, { type: "zedRequested" })).toBe(opening);
    expect(detailReducer(opening, { type: "zedOpened" })).toEqual(withFolder);
    const error = { kind: "toolMissing", message: "no zed" } as const;
    expect(detailReducer(opening, { type: "zedFailed", error })).toEqual({
      ...withFolder,
      actionError: error,
    });
  });

  it("acts once, then reloads the detail", () => {
    const acting = detailReducer(ready, {
      type: "actRequested",
      action: "skip",
    });
    expect(acting).toEqual({ ...ready, acting: "skip" });
    expect(
      detailReducer(acting, { type: "actRequested", action: "unskip" }),
    ).toBe(acting);
    expect(detailReducer(acting, { type: "acted" })).toEqual({
      status: "loading",
      notice: null,
    });
  });

  it("confirms the editorial before acting, and cancel records nothing", () => {
    const asked = detailReducer(ready, { type: "editorialAsked" });
    expect(asked).toMatchObject({ confirmingEditorial: true, acting: null });
    expect(detailReducer(asked, { type: "editorialCancelled" })).toEqual(ready);
    const acting = detailReducer(asked, {
      type: "actRequested",
      action: "editorial",
    });
    expect(acting).toMatchObject({
      acting: "editorial",
      confirmingEditorial: false,
    });
    const reloading = detailReducer(acting, { type: "acted" });
    expect(reloading).toMatchObject({ status: "loading" });
    expect(detailReducer(reloading, { type: "loaded", detail })).toMatchObject({
      status: "ready",
      notice: expect.stringContaining("editorial"),
    });
  });

  it("keeps the detail and records the error when the action fails", () => {
    const acting = detailReducer(ready, {
      type: "actRequested",
      action: "skip",
    });
    const error = { kind: "database" as const, message: "x" };
    const failed = detailReducer(acting, { type: "actFailed", error });
    expect(failed).toEqual({ ...ready, actionError: error });
    expect(
      detailReducer(failed, { type: "actRequested", action: "skip" }),
    ).toMatchObject({ acting: "skip", actionError: null });
  });

  it("ignores an action while not ready", () => {
    expect(
      detailReducer(initialDetailState, {
        type: "actRequested",
        action: "skip",
      }),
    ).toBe(initialDetailState);
  });

  it("opens the judge page once, then clears or keeps the error", () => {
    const opening = detailReducer(ready, { type: "judgeRequested" });
    expect(opening).toEqual({ ...ready, openingJudge: true });
    expect(detailReducer(opening, { type: "judgeRequested" })).toBe(opening);
    expect(detailReducer(opening, { type: "judgeOpened" })).toEqual(ready);
    const failed = detailReducer(opening, {
      type: "judgeFailed",
      error: { kind: "unknown", message: "no browser" },
    });
    expect(failed).toEqual({
      ...ready,
      actionError: { kind: "unknown", message: "no browser" },
    });
  });
});
