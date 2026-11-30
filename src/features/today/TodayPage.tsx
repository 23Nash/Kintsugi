import { useEffect, useReducer } from "react";
import {
  recordAction,
  todayQueue,
  toApiError,
  type OwnerAction,
  type ProblemSummary,
} from "../../lib/api";
import { dueLabel } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Spinner } from "../../ui/Spinner/Spinner";
import { StatusBadge } from "../problems/StatusBadge";
import { initialTodayState, todayReducer } from "./todayMachine";
import "./TodayPage.css";

export type TodayPageProps = {
  /** Changes when a sync finishes; the queue reloads. */
  dataVersion: number;
};

const ACTIONS: { action: OwnerAction; label: string; primary?: boolean }[] = [
  { action: "solved", label: "Solved", primary: true },
  { action: "failed", label: "Failed" },
  { action: "skip", label: "Skip" },
  { action: "snooze", label: "Snooze" },
];

const LADDER_STEPS = 4;

function copy(text: string) {
  // Best effort: the clipboard can be unavailable, and nothing depends on it.
  navigator.clipboard?.writeText(text).catch(() => {});
}

export function TodayPage({ dataVersion }: TodayPageProps) {
  const [state, dispatch] = useReducer(todayReducer, initialTodayState);

  useEffect(() => {
    if (dataVersion > 0) dispatch({ type: "load" });
  }, [dataVersion]);

  useEffect(() => {
    if (state.load !== "loading") return;
    let cancelled = false;
    todayQueue().then(
      (queue) => {
        if (!cancelled) dispatch({ type: "loaded", queue });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [state.load]);

  const acting = state.acting;
  useEffect(() => {
    if (!acting) return;
    let cancelled = false;
    recordAction(acting.problem.id, acting.action).then(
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
  }, [acting]);

  const queue = state.queue;
  const now = new Date();

  function item(problem: ProblemSummary) {
    return (
      <li key={problem.id}>
        <Card className="today-page__item">
          <div className="today-page__title">
            <h2>{problem.name}</h2>
            <span className="today-page__id">{problem.externalId}</span>
            {problem.rating !== null && (
              <span className="today-page__rating">{problem.rating}</span>
            )}
            <StatusBadge status={problem.status} />
          </div>
          <p className="today-page__meta">
            {problem.reviewStep !== null &&
              `Review ${problem.reviewStep} of ${LADDER_STEPS}`}
            {problem.dueAt && ` · ${dueLabel(problem.dueAt, now)}`}
          </p>
          <div
            className="today-page__actions"
            role="group"
            aria-label={`Review ${problem.name}`}
          >
            {ACTIONS.map(({ action, label, primary }) => (
              <Button
                key={action}
                size="sm"
                variant={primary ? "primary" : "secondary"}
                disabled={state.acting !== null}
                onClick={() =>
                  dispatch({ type: "actRequested", problem, action })
                }
              >
                {label}
              </Button>
            ))}
            {problem.url && (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => copy(problem.url ?? "")}
                title={problem.url}
              >
                Copy link
              </Button>
            )}
          </div>
        </Card>
      </li>
    );
  }

  return (
    <div className="today-page">
      <header className="today-page__header">
        <h1>Today</h1>
        {queue && (
          <p className="today-page__summary">
            {queue.doneToday} of {queue.dailyCap} reviews done today
          </p>
        )}
      </header>
      <p role="status" className="today-page__notice">
        {state.notice ?? ""}
      </p>
      {state.error && (
        <p role="alert" className="today-page__error">
          {state.load === "failed" ? "Could not load reviews: " : ""}
          {state.error.message}
        </p>
      )}
      {!queue && state.load === "loading" && (
        <Spinner label="Loading reviews…" showLabel announce={false} />
      )}
      {queue &&
        (queue.items.length === 0 ? (
          <EmptyState icon="check" title="Nothing to review today">
            {queue.more > 0
              ? `You've reached today's cap. ${queue.more} more ${queue.more === 1 ? "is" : "are"} due.`
              : "Failed problems come back here a few days later."}
          </EmptyState>
        ) : (
          <>
            <ul className="today-page__list" aria-label="Reviews">
              {queue.items.map(item)}
            </ul>
            {queue.more > 0 && (
              <p className="today-page__more">
                +{queue.more} more due, over today's cap
              </p>
            )}
          </>
        ))}
    </div>
  );
}
