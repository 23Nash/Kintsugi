import { useEffect, useReducer } from "react";
import {
  openProblemPage,
  recordAction,
  todayQueue,
  toApiError,
  type OwnerAction,
  type ProblemSummary,
  type Suggestion,
} from "../../lib/api";
import { dueLabel } from "../../lib/time";
import { Badge } from "../../ui/Badge/Badge";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Spinner } from "../../ui/Spinner/Spinner";
import { StatusBadge } from "../problems/StatusBadge";
import { LADDER_STEPS } from "../../lib/review";
import { initialTodayState, keyToEvent, todayReducer } from "./todayMachine";
import "./TodayPage.css";

export type TodayPageProps = {
  /** Changes when a sync finishes; the queue reloads. */
  dataVersion: number;
};

const ACTIONS: {
  action: OwnerAction;
  label: string;
  key: string;
  primary?: boolean;
}[] = [
  { action: "solved", label: "Solved", key: "1", primary: true },
  { action: "failed", label: "Failed", key: "2" },
  { action: "skip", label: "Skip", key: "3" },
  { action: "snooze", label: "Snooze", key: "4" },
];

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return true;
  if (target.isContentEditable) return true;
  const editable = target
    .closest("[contenteditable]")
    ?.getAttribute("contenteditable");
  return editable !== null && editable !== undefined && editable !== "false";
}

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

  const starting = state.starting;
  useEffect(() => {
    if (!starting) return;
    let cancelled = false;
    openProblemPage(starting.judge, starting.externalId).then(
      () => {
        if (!cancelled) dispatch({ type: "started" });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "startFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [starting]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.defaultPrevented || isTypingTarget(event.target)) return;
      if (
        event.target instanceof Element &&
        event.target.closest("[role=dialog]")
      )
        return;
      const mapped = keyToEvent(event);
      if (mapped) dispatch(mapped);
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
  const { queue, selected } = state;
  const now = new Date();

  function item(problem: ProblemSummary, index: number) {
    const isSelected = index === selected;
    return (
      <li
        key={problem.id}
        aria-current={isSelected ? "true" : undefined}
        className={
          isSelected
            ? "today-page__row today-page__row--selected"
            : "today-page__row"
        }
      >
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
            {ACTIONS.map(({ action, label, key, primary }) => (
              <Button
                key={action}
                aria-label={label}
                aria-keyshortcuts={key}
                size="sm"
                variant={primary ? "primary" : "secondary"}
                disabled={state.acting !== null}
                onClick={() =>
                  dispatch({ type: "actRequested", problem, action })
                }
              >
                {label} <kbd className="today-page__key">{key}</kbd>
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

  function suggestion(s: Suggestion) {
    return (
      <li key={`${s.judge}:${s.externalId}`}>
        <Card className="today-page__item">
          <div className="today-page__title">
            <h3>{s.name}</h3>
            <span className="today-page__id">{s.externalId}</span>
            <span className="today-page__rating">{s.rating}</span>
            {s.started && <Badge tone="neutral">Started</Badge>}
          </div>
          <p className="today-page__meta">
            Solved by {s.solvedCount.toLocaleString("en-US")}
          </p>
          <div className="today-page__actions">
            <Button
              size="sm"
              variant="secondary"
              disabled={state.starting !== null}
              aria-label={`Start ${s.name}`}
              onClick={() =>
                dispatch({ type: "startRequested", suggestion: s })
              }
            >
              Start
            </Button>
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
      {queue && (
        <section
          className="today-page__suggestions"
          aria-labelledby="today-suggestions"
        >
          <h2 id="today-suggestions">Suggestions</h2>
          {queue.catalogueFetchedAt === null ? (
            <p className="today-page__meta">
              Suggestions appear after the next sync
            </p>
          ) : queue.suggestions.length === 0 ? (
            <p className="today-page__meta">No suggestions right now</p>
          ) : (
            <ul className="today-page__list" aria-label="Suggestions">
              {queue.suggestions.map(suggestion)}
            </ul>
          )}
        </section>
      )}
    </div>
  );
}
