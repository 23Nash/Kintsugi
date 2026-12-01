import { describe, expect, it } from "vitest";
import type { ProblemSummary } from "../../lib/api";
import {
  ROW_LIMIT,
  describeFilter,
  initialProblemsFilter,
  matchProblems,
  problemsFilterReducer,
  visibleProblems,
} from "./problemsFilter";

function p(partial: Partial<ProblemSummary>): ProblemSummary {
  return {
    id: 1,
    judge: "codeforces",
    externalId: "1950/C",
    name: "Clock Conversion",
    url: null,
    rating: null,
    status: "solved",
    everRepaired: false,
    submissions: 1,
    lastSubmittedAt: null,
    dueAt: null,
    reviewStep: null,
    ...partial,
  };
}

const list = [
  p({ id: 1, status: "broken" }),
  p({
    id: 2,
    externalId: "1950/D",
    name: "Product of Binary",
    status: "solved",
  }),
  p({ id: 3, externalId: "7A", name: "Kalevitch and Chess", status: "broken" }),
];

const ids = (xs: ProblemSummary[]) => xs.map((x) => x.id);

describe("problemsFilterReducer", () => {
  it("sets status and search independently", () => {
    const a = problemsFilterReducer(initialProblemsFilter, {
      type: "setStatus",
      status: "broken",
    });
    const b = problemsFilterReducer(a, { type: "setSearch", search: "x" });
    expect(b).toEqual({ status: "broken", search: "x" });
  });
});

describe("matchProblems", () => {
  it("returns everything with the initial filter", () => {
    expect(matchProblems(list, initialProblemsFilter)).toHaveLength(3);
  });

  it("filters by status", () => {
    expect(ids(matchProblems(list, { status: "broken", search: "" }))).toEqual([
      1, 3,
    ]);
  });

  it("searches name and id, ignoring case and surrounding spaces", () => {
    expect(
      ids(matchProblems(list, { status: "all", search: " CHESS " })),
    ).toEqual([3]);
    expect(
      ids(matchProblems(list, { status: "all", search: "1950/d" })),
    ).toEqual([2]);
  });

  it("combines status and search", () => {
    expect(
      ids(matchProblems(list, { status: "broken", search: "1950" })),
    ).toEqual([1]);
  });
});

describe("visibleProblems", () => {
  it("caps rows at the limit and counts the rest", () => {
    const many = Array.from({ length: ROW_LIMIT + 5 }, (_, i) => p({ id: i }));
    const { rows, more } = visibleProblems(many, initialProblemsFilter);
    expect(rows).toHaveLength(ROW_LIMIT);
    expect(more).toBe(5);
  });

  it("reports no overflow under the limit", () => {
    expect(visibleProblems(list, initialProblemsFilter).more).toBe(0);
  });
});

describe("describeFilter", () => {
  it("names the status and the search", () => {
    expect(describeFilter({ status: "broken", search: "dp" })).toBe(
      'status Broken and search "dp"',
    );
    expect(describeFilter({ status: "all", search: "dp" })).toBe('search "dp"');
  });
});
