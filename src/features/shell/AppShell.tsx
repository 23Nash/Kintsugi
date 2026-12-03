import { useEffect, useReducer, useRef } from "react";
import { listAccounts } from "../../lib/api";
import {
  initialProblemsFilter,
  problemsFilterReducer,
} from "../problems/problemsFilter";
import { ProblemDetailPage } from "../problems/ProblemDetailPage";
import { ProblemsPage } from "../problems/ProblemsPage";
import { PracticePage } from "../practice/PracticePage";
import { usePracticeEvents } from "../practice/usePracticeEvents";
import { SettingsPage } from "../settings/SettingsPage";
import { SyncIndicator } from "../sync/SyncIndicator";
import { shouldSyncOnLaunch } from "../sync/launchSync";
import { useSync } from "../sync/useSync";
import { TodayPage } from "../today/TodayPage";
import { TopicsPage } from "../topics/TopicsPage";
import { SCREENS, initialNavState, navReducer, sectionOf } from "./navMachine";
import "./AppShell.css";

/** Sidebar with the sections and the sync indicator; the open screen beside it. */
export function AppShell() {
  const [nav, dispatch] = useReducer(navReducer, initialNavState);
  const [problemsFilter, filterDispatch] = useReducer(
    problemsFilterReducer,
    initialProblemsFilter,
  );
  const sync = useSync();
  const dataVersion = sync.state.finishedRuns;

  // A problem sent by Competitive Companion (or a refusal) brings Practice forward.
  const incoming = usePracticeEvents();
  useEffect(() => {
    if (incoming) dispatch({ type: "navigate", screen: "practice" });
  }, [incoming]);

  // Once per app run, including StrictMode's double effect (refs survive it).
  const launchChecked = useRef(false);
  const start = sync.start;
  useEffect(() => {
    let cancelled = false;
    listAccounts().then(
      (accounts) => {
        if (cancelled || launchChecked.current) return;
        launchChecked.current = true;
        if (shouldSyncOnLaunch(accounts, Date.now())) start();
      },
      () => {},
    );
    return () => {
      cancelled = true;
    };
  }, [start]);

  return (
    <div className="app-shell">
      <nav className="app-shell__sidebar" aria-label="Sections">
        <p className="app-shell__brand">Kintsugi</p>
        <ul className="app-shell__nav">
          {SCREENS.map(({ screen, label }) => (
            <li key={screen}>
              <button
                type="button"
                className="app-shell__link"
                aria-current={sectionOf(nav) === screen ? "page" : undefined}
                onClick={() => dispatch({ type: "navigate", screen })}
              >
                {label}
              </button>
            </li>
          ))}
        </ul>
        <div className="app-shell__footer">
          <SyncIndicator state={sync.state} onSync={sync.start} />
          {import.meta.env.DEV && (
            <a className="app-shell__dev" href="?design=1">
              Design system (dev)
            </a>
          )}
        </div>
      </nav>
      <main className="app-shell__main">
        {nav.screen === "today" && <TodayPage dataVersion={dataVersion} />}
        {nav.screen === "practice" && <PracticePage incoming={incoming} />}
        {nav.screen === "problems" && (
          <ProblemsPage
            dataVersion={dataVersion}
            filter={problemsFilter}
            onFilterChange={filterDispatch}
            onOpenProblem={(problemId) =>
              dispatch({ type: "openProblem", problemId })
            }
          />
        )}
        {nav.screen === "problem" && (
          <ProblemDetailPage
            problemId={nav.problemId}
            dataVersion={dataVersion}
            onBack={() => dispatch({ type: "back" })}
          />
        )}
        {nav.screen === "topics" && (
          <TopicsPage
            dataVersion={dataVersion}
            onOpenTopic={(topic) => {
              // Show the topic's problems, not a stale status or search.
              filterDispatch({ type: "setStatus", status: "all" });
              filterDispatch({ type: "setSearch", search: "" });
              filterDispatch({ type: "setTopic", topic });
              dispatch({ type: "openTopic", topic });
            }}
          />
        )}
        {nav.screen === "settings" && (
          <SettingsPage onAccountAdded={sync.start} dataVersion={dataVersion} />
        )}
      </main>
    </div>
  );
}
