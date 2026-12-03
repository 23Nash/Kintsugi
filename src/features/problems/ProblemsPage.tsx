import { useEffect, useReducer } from "react";
import { listProblems, toApiError, type ProblemSummary } from "../../lib/api";
import { ago, dueLabel } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Input } from "../../ui/Input/Input";
import { Select } from "../../ui/Select/Select";
import { Spinner } from "../../ui/Spinner/Spinner";
import { Table, type Column } from "../../ui/Table/Table";
import { initialProblemsState, problemsReducer } from "./problemsMachine";
import {
  STATUS_OPTIONS,
  describeFilter,
  topicOptions,
  visibleProblems,
  type ProblemsFilter,
  type ProblemsFilterEvent,
  type StatusFilter,
} from "./problemsFilter";
import { StatusBadge } from "./StatusBadge";
import "./ProblemsPage.css";

export type ProblemsPageProps = {
  /** Changes when a sync finishes; the list reloads. */
  dataVersion: number;
  /** Owned by the shell, so it survives leaving the screen. */
  filter: ProblemsFilter;
  onFilterChange: (event: ProblemsFilterEvent) => void;
  /** Opens a problem's detail. */
  onOpenProblem: (id: number) => void;
};

function columns(
  now: Date,
  onOpen: (id: number) => void,
): Column<ProblemSummary>[] {
  return [
    {
      key: "problem",
      header: "Problem",
      cell: (p) => (
        <span className="problems-page__name">
          <Button variant="ghost" size="sm" onClick={() => onOpen(p.id)}>
            {p.name}
          </Button>
          <span className="problems-page__id">{p.externalId}</span>
        </span>
      ),
    },
    {
      key: "rating",
      header: "Rating",
      numeric: true,
      width: "5rem",
      cell: (p) => p.rating ?? "—",
    },
    {
      key: "topics",
      header: "Topics",
      cell: (p) => (p.topics.length > 0 ? p.topics.join(", ") : "�"),
    },
    {
      key: "status",
      header: "Status",
      width: "8rem",
      cell: (p) => <StatusBadge status={p.status} />,
    },
    {
      key: "next",
      header: "Next review",
      width: "10rem",
      cell: (p) => (p.dueAt ? dueLabel(p.dueAt, now) : "—"),
    },
    {
      key: "submissions",
      header: "Submissions",
      numeric: true,
      width: "7rem",
      cell: (p) => p.submissions,
    },
    {
      key: "last",
      header: "Last submitted",
      numeric: true,
      width: "9rem",
      cell: (p) => (p.lastSubmittedAt ? ago(p.lastSubmittedAt, now) : "—"),
    },
  ];
}

export function ProblemsPage({
  dataVersion,
  filter,
  onFilterChange,
  onOpenProblem,
}: ProblemsPageProps) {
  const [state, dispatch] = useReducer(problemsReducer, initialProblemsState);

  useEffect(() => {
    if (dataVersion > 0) dispatch({ type: "load" });
  }, [dataVersion]);

  useEffect(() => {
    if (state.status !== "loading") return;
    let cancelled = false;
    listProblems().then(
      (problems) => {
        if (!cancelled) dispatch({ type: "loaded", problems });
      },
      (error: unknown) => {
        if (!cancelled) dispatch({ type: "failed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [state.status]);

  const counts =
    state.status === "ready"
      ? {
          broken: state.problems.filter((p) => p.status === "broken").length,
          repaired: state.problems.filter((p) => p.everRepaired).length,
        }
      : null;

  const shown =
    state.status === "ready"
      ? visibleProblems(state.problems, filter)
      : { rows: [], more: 0 };

  return (
    <div className="problems-page">
      <header className="problems-page__header">
        <h1>Problems</h1>
        {counts && state.status === "ready" && state.problems.length > 0 && (
          <p className="problems-page__summary">
            {state.problems.length} problems · {counts.broken} broken ·{" "}
            {counts.repaired} repaired
          </p>
        )}
      </header>
      {state.status === "loading" && (
        <Spinner label="Loading problems…" showLabel />
      )}
      {state.status === "failed" && (
        <p role="alert" className="problems-page__error">
          Could not load problems: {state.error.message}
        </p>
      )}
      {state.status === "ready" && state.problems.length === 0 && (
        <EmptyState title="No problems yet">
          Add your Codeforces handle in Settings and sync.
        </EmptyState>
      )}
      {state.status === "ready" && state.problems.length > 0 && (
        <>
          <div className="problems-page__filters">
            <Select
              label="Status"
              size="sm"
              value={filter.status}
              onChange={(e) =>
                onFilterChange({
                  type: "setStatus",
                  status: e.target.value as StatusFilter,
                })
              }
            >
              {STATUS_OPTIONS.map((o) => (
                <option key={o.value} value={o.value}>
                  {o.label}
                </option>
              ))}
            </Select>
            <Select
              label="Topic"
              size="sm"
              value={filter.topic}
              onChange={(e) =>
                onFilterChange({ type: "setTopic", topic: e.target.value })
              }
            >
              <option value="">All topics</option>
              {topicOptions(state.problems).map((t) => (
                <option key={t} value={t}>
                  {t}
                </option>
              ))}
            </Select>
            <Input
              label="Search"
              size="sm"
              type="search"
              placeholder="Name or problem id"
              value={filter.search}
              onChange={(e) =>
                onFilterChange({ type: "setSearch", search: e.target.value })
              }
            />
          </div>
          {shown.rows.length === 0 ? (
            <EmptyState title="No matching problems">
              Nothing matches {describeFilter(filter)}.
            </EmptyState>
          ) : (
            <>
              <Table
                caption="Problems"
                columns={columns(new Date(), onOpenProblem)}
                rows={shown.rows}
                rowKey={(p) => String(p.id)}
                zebra
                maxHeight="calc(100vh - 14rem)"
              />
              {shown.more > 0 && (
                <p className="problems-page__more">{shown.more} more match</p>
              )}
            </>
          )}
        </>
      )}
    </div>
  );
}
