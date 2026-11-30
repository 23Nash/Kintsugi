import { useEffect, useReducer } from "react";
import { listProblems, toApiError, type ProblemSummary } from "../../lib/api";
import { ago, dueLabel } from "../../lib/time";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Spinner } from "../../ui/Spinner/Spinner";
import { Table, type Column } from "../../ui/Table/Table";
import { initialProblemsState, problemsReducer } from "./problemsMachine";
import { StatusBadge } from "./StatusBadge";
import "./ProblemsPage.css";

export type ProblemsPageProps = {
  /** Changes when a sync finishes; the list reloads. */
  dataVersion: number;
};

function columns(now: Date): Column<ProblemSummary>[] {
  return [
    {
      key: "problem",
      header: "Problem",
      cell: (p) => (
        <span className="problems-page__name">
          <span>{p.name}</span>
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

export function ProblemsPage({ dataVersion }: ProblemsPageProps) {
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
      {state.status === "ready" &&
        (state.problems.length === 0 ? (
          <EmptyState title="No problems yet">
            Add your Codeforces handle in Settings and sync.
          </EmptyState>
        ) : (
          <Table
            caption="Problems"
            columns={columns(new Date())}
            rows={state.problems}
            rowKey={(p) => String(p.id)}
            zebra
            maxHeight="calc(100vh - 10rem)"
          />
        ))}
    </div>
  );
}
