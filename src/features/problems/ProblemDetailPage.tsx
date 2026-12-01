import { useEffect, useReducer } from "react";
import {
  getProblem,
  recordAction,
  toApiError,
  type SubmissionRow,
} from "../../lib/api";
import { dueLabel } from "../../lib/time";
import { Badge } from "../../ui/Badge/Badge";
import { Button } from "../../ui/Button/Button";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Spinner } from "../../ui/Spinner/Spinner";
import { Table, type Column } from "../../ui/Table/Table";
import { VerdictBadge } from "../../ui/VerdictBadge/VerdictBadge";
import { detailReducer, initialDetailState } from "./problemDetailMachine";
import { StatusBadge } from "./StatusBadge";
import "./ProblemDetailPage.css";

export type ProblemDetailPageProps = {
  problemId: number;
  /** Changes when a sync finishes; the detail reloads. */
  dataVersion: number;
  onBack: () => void;
};

const LADDER_STEPS = 4;

const columns: Column<SubmissionRow>[] = [
  {
    key: "verdict",
    header: "Verdict",
    cell: (s) =>
      s.verdict === "other" ? (
        <Badge>{s.rawVerdict ?? "Other"}</Badge>
      ) : (
        <VerdictBadge verdict={s.verdict} />
      ),
  },
  {
    key: "time",
    header: "Submitted",
    numeric: true,
    width: "12rem",
    cell: (s) => new Date(s.submittedAt).toLocaleString(),
  },
  {
    key: "language",
    header: "Language",
    width: "12rem",
    cell: (s) => s.language ?? "—",
  },
];

export function ProblemDetailPage({
  problemId,
  dataVersion,
  onBack,
}: ProblemDetailPageProps) {
  const [state, dispatch] = useReducer(detailReducer, initialDetailState);

  useEffect(() => {
    if (dataVersion > 0) dispatch({ type: "load" });
  }, [dataVersion]);

  useEffect(() => {
    if (state.status !== "loading") return;
    let cancelled = false;
    getProblem(problemId).then(
      (detail) => {
        if (!cancelled) dispatch({ type: "loaded", detail });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [state.status, problemId]);

  const acting = state.status === "ready" ? state.acting : null;
  useEffect(() => {
    if (acting === null) return;
    let cancelled = false;
    recordAction(problemId, acting).then(
      () => {
        if (!cancelled) dispatch({ type: "acted" });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "actFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [acting, problemId]);

  const now = new Date();

  return (
    <div className="problem-detail">
      <div>
        <Button variant="ghost" size="sm" onClick={onBack}>
          Back to Problems
        </Button>
      </div>
      {state.status === "loading" && (
        <Spinner label="Loading problem…" showLabel />
      )}
      {state.status === "notFound" && (
        <EmptyState title="Problem not found">
          This problem no longer exists.
        </EmptyState>
      )}
      {state.status === "failed" && (
        <p role="alert" className="problem-detail__error">
          Could not load problem: {state.error.message}
        </p>
      )}
      {state.status === "ready" && (
        <>
          <header className="problem-detail__header">
            <h1>{state.detail.problem.name}</h1>
            <span className="problem-detail__id">
              {state.detail.problem.externalId}
            </span>
            {state.detail.problem.rating !== null && (
              <span className="problem-detail__rating">
                {state.detail.problem.rating}
              </span>
            )}
            <StatusBadge status={state.detail.problem.status} />
            {state.detail.problem.everRepaired &&
              state.detail.problem.status !== "repaired" && (
                <Badge tone="gold" icon="seam">
                  Repaired before
                </Badge>
              )}
          </header>
          <p className="problem-detail__meta">
            {state.detail.problem.dueAt
              ? `Next review: ${dueLabel(state.detail.problem.dueAt, now)}`
              : "No review scheduled"}
            {state.detail.problem.reviewStep !== null &&
              ` · Review ${state.detail.problem.reviewStep} of ${LADDER_STEPS}`}
          </p>
          <div className="problem-detail__actions">
            {state.detail.problem.status === "retired" ? (
              <Button
                disabled={state.acting !== null}
                onClick={() =>
                  dispatch({ type: "actRequested", action: "unskip" })
                }
              >
                Unskip
              </Button>
            ) : (
              <Button
                disabled={state.acting !== null}
                onClick={() =>
                  dispatch({ type: "actRequested", action: "skip" })
                }
              >
                Skip
              </Button>
            )}
          </div>
          {state.detail.submissions.length === 0 ? (
            <EmptyState title="No submissions">
              Nothing has been submitted for this problem.
            </EmptyState>
          ) : (
            <Table
              caption="Submissions"
              columns={columns}
              rows={state.detail.submissions}
              rowKey={(s) => String(s.id)}
              zebra
            />
          )}
        </>
      )}
    </div>
  );
}
