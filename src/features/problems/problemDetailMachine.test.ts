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
} as unknown as ProblemDetail;

const ready: DetailState = { status: "ready", detail, acting: null };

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
    });
  });

  it("fails when the action fails", () => {
    const acting = detailReducer(ready, {
      type: "actRequested",
      action: "skip",
    });
    expect(
      detailReducer(acting, {
        type: "actFailed",
        error: { kind: "database", message: "x" },
      }).status,
    ).toBe("failed");
  });

  it("ignores an action while not ready", () => {
    expect(
      detailReducer(initialDetailState, {
        type: "actRequested",
        action: "skip",
      }),
    ).toBe(initialDetailState);
  });
});
