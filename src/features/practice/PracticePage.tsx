import { useEffect, useReducer } from "react";
import {
  getFolder,
  listFolders,
  onPracticeRun,
  openInZed,
  openProblemPage,
  practiceStatus,
  runTests,
  toApiError,
} from "../../lib/api";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { EmptyState } from "../../ui/EmptyState/EmptyState";
import { Spinner } from "../../ui/Spinner/Spinner";
import {
  initialPracticeState,
  listenerText,
  practiceReducer,
  reportSummary,
} from "./practiceMachine";
import { RunResults } from "./RunResults";
import type { PracticeIncoming } from "./usePracticeEvents";
import "./PracticePage.css";

export type PracticePageProps = {
  /** The latest listener event; the shell keeps it so a screen switch loses nothing. */
  incoming: PracticeIncoming | null;
};

export function PracticePage({ incoming }: PracticePageProps) {
  const [state, dispatch] = useReducer(practiceReducer, initialPracticeState);

  useEffect(() => {
    if (state.status !== "loading") return;
    let cancelled = false;
    Promise.all([listFolders(), practiceStatus()]).then(
      ([folders, status]) => {
        if (!cancelled)
          dispatch({ type: "loaded", folders, listener: status.listener });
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

  const opening = state.status === "ready" ? state.opening : null;
  useEffect(() => {
    if (opening === null) return;
    let cancelled = false;
    openInZed(opening).then(
      () => {
        if (!cancelled) dispatch({ type: "opened" });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "openFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [opening]);

  const openingJudge = state.status === "ready" ? state.openingJudge : null;
  const judgeFolder =
    state.status === "ready"
      ? (state.folders.find((f) => f.id === openingJudge) ?? null)
      : null;
  useEffect(() => {
    if (judgeFolder === null) return;
    let cancelled = false;
    openProblemPage(judgeFolder.judge, judgeFolder.externalId).then(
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
  }, [judgeFolder]);

  const running = state.status === "ready" ? state.running : null;
  useEffect(() => {
    if (running === null) return;
    let cancelled = false;
    runTests(running).then(
      (report) => {
        if (!cancelled)
          dispatch({ type: "runFinished", folderId: running, report });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "runFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [running]);

  const selectedId = state.status === "ready" ? state.selectedId : null;
  useEffect(() => {
    if (selectedId === null) return;
    let cancelled = false;
    getFolder(selectedId).then(
      (detail) => {
        if (!cancelled && detail.report)
          dispatch({
            type: "reportLoaded",
            folderId: selectedId,
            report: detail.report,
          });
      },
      () => {},
    );
    return () => {
      cancelled = true;
    };
  }, [selectedId]);

  useEffect(() => {
    let cancelled = false;
    let stop: (() => void) | null = null;
    onPracticeRun(({ folderId, report }) =>
      dispatch({ type: "reportReceived", folderId, report }),
    ).then(
      (unlisten) => {
        if (cancelled) unlisten();
        else stop = unlisten;
      },
      () => {},
    );
    return () => {
      cancelled = true;
      stop?.();
    };
  }, []);

  useEffect(() => {
    if (!incoming) return;
    dispatch(
      incoming.kind === "received"
        ? { type: "received", folder: incoming.folder }
        : { type: "rejected", message: incoming.message },
    );
  }, [incoming]);

  const folders = state.status === "ready" ? state.folders : [];
  const selected =
    state.status === "ready"
      ? (folders.find((f) => f.id === state.selectedId) ?? null)
      : null;
  const report =
    selected && state.status === "ready"
      ? state.reports[selected.id]
      : undefined;
  const message =
    state.status === "ready" || state.status === "loading"
      ? state.message
      : null;

  return (
    <div className="practice-page">
      <header className="practice-page__header">
        <h1>Practice</h1>
        {state.status === "ready" && (
          <p role="status" className="practice-page__listener">
            {listenerText(state.listener)}
          </p>
        )}
      </header>
      <div className="practice-page__live" aria-live="polite">
        {report ? reportSummary(report) : ""}
      </div>
      {message && (
        <p role="alert" className="practice-page__message">
          {message}{" "}
          <Button
            size="sm"
            variant="ghost"
            onClick={() => dispatch({ type: "messageDismissed" })}
          >
            Dismiss
          </Button>
        </p>
      )}
      {state.status === "loading" && (
        <Spinner label="Loading folders…" showLabel announce={false} />
      )}
      {state.status === "failed" && (
        <p role="alert" className="practice-page__error">
          Could not load folders: {state.error.message}{" "}
          <Button
            size="sm"
            variant="ghost"
            onClick={() => dispatch({ type: "reload" })}
          >
            Try again
          </Button>
        </p>
      )}
      {state.status === "ready" &&
        (folders.length === 0 ? (
          <EmptyState icon="inbox" title="No Solution folders yet">
            Open a Codeforces problem and click Competitive Companion. The
            folder appears here.
          </EmptyState>
        ) : (
          <div className="practice-page__body">
            <ul className="practice-page__list" aria-label="Solution folders">
              {folders.map((folder) => (
                <li key={folder.id}>
                  <button
                    type="button"
                    className="practice-page__folder"
                    aria-current={
                      folder.id === selected?.id ? "true" : undefined
                    }
                    onClick={() =>
                      dispatch({ type: "selected", id: folder.id })
                    }
                  >
                    <span className="practice-page__folder-name">
                      {folder.name}
                    </span>
                    <span className="practice-page__folder-id">
                      {folder.judge} {folder.externalId}
                    </span>
                  </button>
                </li>
              ))}
            </ul>
            {selected && (
              <Card title={selected.name} className="practice-page__detail">
                <div className="practice-page__actions">
                  <Button
                    disabled={state.opening !== null}
                    onClick={() => dispatch({ type: "openRequested" })}
                  >
                    Open in Zed
                  </Button>
                  <Button
                    disabled={state.openingJudge !== null}
                    onClick={() => dispatch({ type: "judgeRequested" })}
                  >
                    Open on judge
                  </Button>
                  <Button
                    variant="primary"
                    disabled={
                      state.running !== null || selected.runsOffReason !== null
                    }
                    onClick={() => dispatch({ type: "runRequested" })}
                  >
                    {state.running === selected.id ? "Running�" : "Run tests"}
                  </Button>
                </div>
                <dl className="practice-page__facts">
                  <dt>Judge</dt>
                  <dd>
                    {selected.judge} {selected.externalId}
                  </dd>
                  <dt>Folder</dt>
                  <dd className="practice-page__path">{selected.path}</dd>
                  <dt>Source</dt>
                  <dd className="practice-page__path">{selected.sourceFile}</dd>
                  {selected.timeLimitMs !== null && (
                    <>
                      <dt>Time limit</dt>
                      <dd>{selected.timeLimitMs} ms</dd>
                    </>
                  )}
                  {selected.memoryLimitMb !== null && (
                    <>
                      <dt>Memory limit</dt>
                      <dd>{selected.memoryLimitMb} MB</dd>
                    </>
                  )}
                </dl>
                {selected.runsOffReason && (
                  <p className="practice-page__runs-off">
                    Local runs are off: {selected.runsOffReason}.
                  </p>
                )}
                {report && report.kind !== "runsDisabled" && (
                  <RunResults report={report} />
                )}
              </Card>
            )}
          </div>
        ))}
    </div>
  );
}
