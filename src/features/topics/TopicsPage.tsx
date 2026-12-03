import { useEffect, useReducer } from "react";
import {
  getTopicReport,
  openProblemPage,
  toApiError,
  type RatingBand,
  type TopicReport,
} from "../../lib/api";
import { Badge } from "../../ui/Badge/Badge";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Meter } from "../../ui/Meter/Meter";
import { Table, type Column } from "../../ui/Table/Table";
import { Spinner } from "../../ui/Spinner/Spinner";
import {
  describeTopic,
  initialTopicsState,
  topicsReducer,
} from "./topicsMachine";
import "./TopicsPage.css";

export type TopicsPageProps = {
  /** Changes when a sync finishes; the report reloads. */
  dataVersion: number;
  /** Called with the topic when its row is clicked or Enter is pressed on it. */
  onOpenTopic: (topic: string) => void;
};

/** Rating scale the topic bars share; levels outside it clamp. */
const BAR_MIN = 800;
const BAR_MAX = 2800;

function count(n: number, noun: string): string {
  return `${n} ${noun}`;
}

function percent(x: number): string {
  return `${Math.round(x * 100)}%`;
}

const BAND_COLUMNS: readonly Column<RatingBand>[] = [
  { key: "band", header: "Band", cell: (b) => `${b.low}–${b.high}` },
  { key: "n", header: "Problems", numeric: true, cell: (b) => b.n },
  { key: "clean", header: "Clean", numeric: true, cell: (b) => b.clean },
  {
    key: "rate",
    header: "Clean rate",
    numeric: true,
    cell: (b) => percent(b.cleanRate),
  },
  {
    key: "bound",
    header: "Cautious rate",
    numeric: true,
    cell: (b) => percent(b.lowerBound),
  },
];

function ceilingText(report: TopicReport): string {
  const { comfortCeiling, bands } = report;
  if (comfortCeiling === null)
    return "No ceiling yet: no band has enough clean first attempts.";
  const band = bands.find((b) => b.low === comfortCeiling);
  return band
    ? `Comfort ceiling: ${band.low}–${band.high}`
    : `Comfort ceiling: ${comfortCeiling}`;
}

function footnote(report: TopicReport): string {
  const { unrated, notInCatalogue, otherJudge } = report.leftOut;
  const parts = [
    unrated > 0 && `${count(unrated, "unrated")}`,
    notInCatalogue > 0 && `${count(notInCatalogue, "not in the catalogue")}`,
    otherJudge > 0 && `${count(otherJudge, "from other judges")}`,
  ].filter(Boolean);
  const left =
    parts.length > 0 ? `Left out: ${parts.join(", ")}. ` : "Nothing left out. ";
  return `${left}${count(report.unmappedTags, "unmapped tags")}.`;
}

export function TopicsPage({ dataVersion, onOpenTopic }: TopicsPageProps) {
  const [state, dispatch] = useReducer(topicsReducer, initialTopicsState);

  useEffect(() => {
    if (dataVersion > 0) dispatch({ type: "load" });
  }, [dataVersion]);

  useEffect(() => {
    if (state.status !== "loading") return;
    let cancelled = false;
    getTopicReport().then(
      (report) => {
        if (!cancelled) dispatch({ type: "loaded", report });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [state.status]);

  const starting = state.status === "loaded" ? state.starting : null;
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

  return (
    <div className="topics-page">
      <header className="topics-page__header">
        <h1>Topics</h1>
        {state.status === "loaded" && (
          <p className="topics-page__summary">
            Your level: {Math.round(state.report.level)} (
            {state.report.levelSource === "override"
              ? "set by you"
              : "worked out from your first attempts"}
            )
          </p>
        )}
      </header>
      {state.status === "loading" && (
        <Spinner label="Loading topics…" showLabel announce={false} />
      )}
      {state.status === "error" && (
        <p role="alert" className="topics-page__error">
          Could not load topics: {state.error.message}
        </p>
      )}
      {state.status === "empty" &&
        (state.reason === "syncFirst" ? (
          <EmptyState icon="inbox" title="Sync first">
            The problem list has not been fetched yet. Sync, then Topics can
            tell problems apart by topic.
          </EmptyState>
        ) : (
          <EmptyState icon="inbox" title="No rated attempts yet">
            Topics appear once you have first attempts on rated Codeforces
            problems.
          </EmptyState>
        ))}
      {state.status === "empty" && (
        <p className="topics-page__footnote">{footnote(state.report)}</p>
      )}
      {state.status === "loaded" && (
        <>
          <Card title="Topics, weakest first">
            {state.report.topics.length === 0 && (
              <p className="topics-page__none">
                No topics: the tags on your rated problems are dropped or
                unmapped.
              </p>
            )}
            <ul className="topics-page__list">
              {state.report.topics.map((row) => (
                <li
                  key={row.topic}
                  className={
                    row.enoughData
                      ? "topics-page__row"
                      : "topics-page__row topics-page__row--muted"
                  }
                  tabIndex={0}
                  aria-label={describeTopic(row)}
                  onClick={() => onOpenTopic(row.topic)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") onOpenTopic(row.topic);
                  }}
                >
                  <span className="topics-page__topic">{row.topic}</span>
                  <span className="topics-page__level" aria-hidden="true">
                    {Math.round(row.level)} ± {Math.round(row.se)}
                  </span>
                  <span className="topics-page__bar">
                    <Meter
                      value={row.level}
                      min={BAR_MIN}
                      max={BAR_MAX}
                      reference={state.report.level}
                      muted={!row.enoughData}
                      label={`${row.topic} level ${Math.round(row.level)}, your overall level ${Math.round(state.report.level)}`}
                    />
                  </span>
                  <span className="topics-page__n" aria-hidden="true">
                    {row.n} {row.n === 1 ? "problem" : "problems"}
                  </span>
                  <span className="topics-page__marker" aria-hidden="true">
                    {!row.enoughData ? (
                      <Badge tone="neutral">Not enough data</Badge>
                    ) : row.weak ? (
                      <Badge tone="accent">Weak</Badge>
                    ) : null}
                  </span>
                </li>
              ))}
            </ul>
          </Card>
          <Card title="Rating bands">
            <p className="topics-page__ceiling">{ceilingText(state.report)}</p>
            <Table
              caption="Results per rating band"
              columns={BAND_COLUMNS}
              rows={state.report.bands}
              rowKey={(b) => String(b.low)}
            />
          </Card>
          {state.report.practiceNext.length > 0 && (
            <Card title="Practice next">
              {state.startError && (
                <p role="alert" className="topics-page__error">
                  Could not open the problem: {state.startError.message}
                </p>
              )}
              {state.report.practiceNext.map((entry) => (
                <section key={entry.topic} className="topics-page__practice">
                  <h3>{entry.topic}</h3>
                  {entry.problems.length === 0 ? (
                    <p className="topics-page__none">
                      No unsolved problems in the catalogue match this topic
                      just above your level.
                    </p>
                  ) : (
                    <ul className="topics-page__problems">
                      {entry.problems.map((s) => (
                        <li
                          key={`${s.judge}:${s.externalId}`}
                          className="topics-page__problem"
                        >
                          <span className="topics-page__problem-name">
                            {s.name}
                          </span>
                          <span className="topics-page__problem-id">
                            {s.externalId}
                          </span>
                          <span className="topics-page__n">{s.rating}</span>
                          {s.started && <Badge tone="neutral">Started</Badge>}
                          <Button
                            size="sm"
                            variant="secondary"
                            disabled={state.starting !== null}
                            aria-label={`Start ${s.name}`}
                            onClick={() =>
                              dispatch({
                                type: "startRequested",
                                suggestion: s,
                              })
                            }
                          >
                            Start
                          </Button>
                        </li>
                      ))}
                    </ul>
                  )}
                </section>
              ))}
            </Card>
          )}
          <p className="topics-page__footnote">{footnote(state.report)}</p>
        </>
      )}
    </div>
  );
}
