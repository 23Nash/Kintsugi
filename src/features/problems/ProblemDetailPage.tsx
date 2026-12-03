import { useEffect, useReducer } from "react";
import {
  getProblem,
  openInZed,
  openProblemPage,
  recordAction,
  toApiError,
  type ActionRow,
  type SubmissionRow,
} from "../../lib/api";
import { LADDER_STEPS } from "../../lib/review";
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
  {
    key: "runTime",
    header: "Time",
    numeric: true,
    mono: true,
    width: "6rem",
    cell: (s) => (s.timeMs === null ? "—" : `${s.timeMs} ms`),
  },
  {
    key: "memory",
    header: "Memory",
    numeric: true,
    mono: true,
    width: "6rem",
    cell: (s) => (s.memoryBytes === null ? "—" : formatMemory(s.memoryBytes)),
  },
];

const ACTION_LABELS: Record<ActionRow["kind"], string> = {
  solved: "Solved",
  failed: "Failed",
  skip: "Skipped",
  unskip: "Unskipped",
  snooze: "Snoozed",
};

function actionLabel(a: ActionRow): string {
  return a.reason === "editorial"
    ? "Read the editorial"
    : ACTION_LABELS[a.kind];
}

function formatMemory(bytes: number): string {
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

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

  const openingJudge = state.status === "ready" && state.openingJudge;
  const judgeProblem = state.status === "ready" ? state.detail.problem : null;
  useEffect(() => {
    if (!openingJudge || !judgeProblem) return;
    let cancelled = false;
    openProblemPage(judgeProblem.judge, judgeProblem.externalId).then(
      () => {
        if (!cancelled) dispatch({ type: "judgeOpened" });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "judgeFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [openingJudge, judgeProblem]);

  const zedFolderId =
    state.status === "ready" && state.openingZed
      ? (state.detail.folder?.id ?? null)
      : null;
  useEffect(() => {
    if (zedFolderId === null) return;
    let cancelled = false;
    openInZed(zedFolderId).then(
      () => {
        if (!cancelled) dispatch({ type: "zedOpened" });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "zedFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [zedFolderId]);

  const problem = state.status === "ready" ? state.detail.problem : null;
  const submissions = state.status === "ready" ? state.detail.submissions : [];
  const actions = state.status === "ready" ? state.detail.actions : [];
  const notice =
    state.status === "ready" || state.status === "loading"
      ? state.notice
      : null;
  const now = new Date();

  return (
    <div className="problem-detail">
      <p role="status" className="ui-visually-hidden">
        {notice ?? ""}
      </p>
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
      {state.status === "ready" && problem && (
        <>
          <header className="problem-detail__header">
            <h1>{problem.name}</h1>
            <span className="problem-detail__id">{problem.externalId}</span>
            {problem.rating !== null && (
              <span className="problem-detail__rating">{problem.rating}</span>
            )}
            <StatusBadge status={problem.status} />
            {problem.everRepaired && problem.status !== "repaired" && (
              <Badge tone="gold" icon="seam">
                Repaired before
              </Badge>
            )}
          </header>
          <p className="problem-detail__meta">
            {problem.dueAt
              ? `Next review: ${dueLabel(problem.dueAt, now)}`
              : "No review scheduled"}
            {problem.reviewStep !== null &&
              ` · Review ${problem.reviewStep} of ${LADDER_STEPS}`}
          </p>
          {problem.topics.length > 0 && (
            <p className="problem-detail__meta">
              Topics: {problem.topics.join(", ")}
            </p>
          )}
          {state.actionError && (
            <p role="alert" className="problem-detail__error">
              {state.actionError.message}
            </p>
          )}
          <div className="problem-detail__actions">
            <Button
              disabled={state.openingJudge}
              onClick={() => dispatch({ type: "judgeRequested" })}
            >
              Open on judge
            </Button>
            {state.detail.folder && (
              <Button
                disabled={state.openingZed}
                onClick={() => dispatch({ type: "zedRequested" })}
              >
                Open in Zed
              </Button>
            )}
            {problem.status === "retired" ? (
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
            {state.confirmingEditorial ? (
              <span
                className="problem-detail__confirm"
                role="group"
                aria-label="Confirm editorial"
              >
                <span>It counts as a failure now. Record it?</span>
                <Button
                  disabled={state.acting !== null}
                  onClick={() =>
                    dispatch({ type: "actRequested", action: "editorial" })
                  }
                >
                  Confirm
                </Button>
                <Button
                  variant="ghost"
                  onClick={() => dispatch({ type: "editorialCancelled" })}
                >
                  Cancel
                </Button>
              </span>
            ) : (
              <Button
                disabled={state.acting !== null}
                onClick={() => dispatch({ type: "editorialAsked" })}
              >
                I read the editorial
              </Button>
            )}
          </div>
          {actions.length > 0 && (
            <section aria-labelledby="owner-actions-heading">
              <h2 id="owner-actions-heading">Your actions</h2>
              <ul className="problem-detail__history">
                {actions.map((a, i) => (
                  <li key={`${a.createdAt}-${i}`}>
                    <span>{actionLabel(a)}</span>{" "}
                    <time dateTime={a.createdAt}>
                      {new Date(a.createdAt).toLocaleString()}
                    </time>
                  </li>
                ))}
              </ul>
            </section>
          )}
          {submissions.length === 0 ? (
            <EmptyState title="No submissions">
              Nothing has been submitted for this problem.
            </EmptyState>
          ) : (
            <Table
              caption="Submissions"
              columns={columns}
              rows={submissions}
              rowKey={(s) => String(s.id)}
              zebra
            />
          )}
        </>
      )}
    </div>
  );
}
