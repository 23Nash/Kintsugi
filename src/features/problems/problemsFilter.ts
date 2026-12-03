// Pure filter state and selector for the Problems list. No React, no I/O.
import type { ProblemStatus, ProblemSummary } from "../../lib/api";

/** At most this many matching rows render. */
export const ROW_LIMIT = 200;

export type StatusFilter = "all" | ProblemStatus;

/** An empty topic means no topic filter. */
export type ProblemsFilter = {
  status: StatusFilter;
  search: string;
  topic: string;
};

export type ProblemsFilterEvent =
  | { type: "setStatus"; status: StatusFilter }
  | { type: "setSearch"; search: string }
  | { type: "setTopic"; topic: string }
  /** Reset to one topic with no status or search, so no stale filter hides rows. */
  | { type: "showTopic"; topic: string };

export const initialProblemsFilter: ProblemsFilter = {
  status: "all",
  search: "",
  topic: "",
};

export const STATUS_OPTIONS: { value: StatusFilter; label: string }[] = [
  { value: "all", label: "All statuses" },
  { value: "broken", label: "Broken" },
  { value: "repaired", label: "Repaired" },
  { value: "solved", label: "Solved" },
  { value: "mastered", label: "Mastered" },
  { value: "retired", label: "Retired" },
  { value: "attempted", label: "Attempted" },
];

export function problemsFilterReducer(
  state: ProblemsFilter,
  event: ProblemsFilterEvent,
): ProblemsFilter {
  switch (event.type) {
    case "setStatus":
      return { ...state, status: event.status };
    case "setSearch":
      return { ...state, search: event.search };
    case "setTopic":
      return { ...state, topic: event.topic };
    case "showTopic":
      return { status: "all", search: "", topic: event.topic };
  }
}

/** Problems matching status, topic and a case-insensitive name or id search. */
export function matchProblems(
  problems: ProblemSummary[],
  filter: ProblemsFilter,
): ProblemSummary[] {
  const needle = filter.search.trim().toLowerCase();
  return problems.filter(
    (p) =>
      (filter.status === "all" || p.status === filter.status) &&
      (filter.topic === "" || p.topics.includes(filter.topic)) &&
      (needle === "" ||
        p.name.toLowerCase().includes(needle) ||
        p.externalId.toLowerCase().includes(needle)),
  );
}

/** The rows to render and how many matches are left out. */
export function visibleProblems(
  problems: ProblemSummary[],
  filter: ProblemsFilter,
): { rows: ProblemSummary[]; more: number } {
  const matches = matchProblems(problems, filter);
  return {
    rows: matches.slice(0, ROW_LIMIT),
    more: Math.max(0, matches.length - ROW_LIMIT),
  };
}

/** Distinct topics across the problems, sorted, for the Topic filter. */
export function topicOptions(problems: ProblemSummary[]): string[] {
  return [...new Set(problems.flatMap((p) => p.topics))].sort();
}

/** Names the active filter for the empty state. */
export function describeFilter(filter: ProblemsFilter): string {
  const status = STATUS_OPTIONS.find((o) => o.value === filter.status);
  const parts: string[] = [];
  if (filter.status !== "all" && status) parts.push(`status ${status.label}`);
  if (filter.topic !== "") parts.push(`topic ${filter.topic}`);
  const search = filter.search.trim();
  if (search !== "") parts.push(`search "${search}"`);
  return parts.join(" and ");
}
