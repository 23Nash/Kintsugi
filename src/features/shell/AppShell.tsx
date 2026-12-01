import { useReducer } from "react";
import { ProblemsPage } from "../problems/ProblemsPage";
import { SettingsPage } from "../settings/SettingsPage";
import { SyncIndicator } from "../sync/SyncIndicator";
import { useSync } from "../sync/useSync";
import { TodayPage } from "../today/TodayPage";
import { SCREENS, initialNavState, navReducer } from "./navMachine";
import "./AppShell.css";

/** Sidebar with the sections and the sync indicator; the open screen beside it. */
export function AppShell() {
  const [nav, dispatch] = useReducer(navReducer, initialNavState);
  const sync = useSync();
  const dataVersion = sync.state.finishedRuns;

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
                aria-current={nav.screen === screen ? "page" : undefined}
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
        {nav.screen === "problems" && (
          <ProblemsPage dataVersion={dataVersion} />
        )}
        {nav.screen === "settings" && (
          <SettingsPage onAccountAdded={sync.start} dataVersion={dataVersion} />
        )}
      </main>
    </div>
  );
}
