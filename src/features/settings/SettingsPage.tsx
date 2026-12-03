import { useEffect, useReducer, useRef, type FormEvent } from "react";
import {
  addAccount,
  getSettings,
  getTopicReport,
  listAccounts,
  practiceStatus,
  removeAccount,
  setDailyCap,
  setLevelOverride,
  setListenerPort,
  setSolutionsRoot,
  setTrackFailuresSince,
  toApiError,
} from "../../lib/api";
import { ago } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { Input } from "../../ui/Input/Input";
import { Spinner } from "../../ui/Spinner/Spinner";
import { HealthCard } from "../health/HealthCard";
import { jdkText, listenerText, zedText } from "../practice/practiceMachine";
import { accountsReducer, initialAccountsState } from "./accountsMachine";
import { capReducer, initialCapState } from "./capMachine";
import { initialLevelState, isLevelDirty, levelReducer } from "./levelMachine";
import {
  initialPracticeSettingsState,
  isPortDirty,
  isRootDirty,
  practiceSettingsReducer,
} from "./practiceSettingsMachine";
import {
  initialTrackingState,
  isDirty,
  trackingReducer,
} from "./trackingMachine";
import "./SettingsPage.css";

export type SettingsPageProps = {
  /** Called after a handle is added, so its history can sync right away. */
  onAccountAdded: () => void;
  /** Changes when a sync finishes, to refresh each handle's last sync. */
  dataVersion: number;
};

/** The level worked out from first attempts; null when the report cannot be read. */
function workedOutLevel(): Promise<number | null> {
  return getTopicReport().then(
    (report) => report.inferredLevel,
    () => null,
  );
}

export function SettingsPage({
  onAccountAdded,
  dataVersion,
}: SettingsPageProps) {
  const [state, dispatch] = useReducer(accountsReducer, initialAccountsState);

  useEffect(() => {
    if (dataVersion > 0) dispatch({ type: "reload" });
  }, [dataVersion]);

  useEffect(() => {
    if (state.status !== "loading") return;
    let cancelled = false;
    listAccounts().then(
      (accounts) => {
        if (!cancelled) dispatch({ type: "loaded", accounts });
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

  const adding = state.status === "ready" ? state.adding : null;
  useEffect(() => {
    if (adding === null) return;
    let cancelled = false;
    addAccount(adding).then(
      (account) => {
        if (cancelled) return;
        dispatch({ type: "added", account });
        onAccountAdded();
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "requestFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [adding, onAccountAdded]);

  const removingId = state.status === "ready" ? state.removingId : null;
  useEffect(() => {
    if (removingId === null) return;
    let cancelled = false;
    removeAccount(removingId).then(
      () => {
        if (!cancelled) dispatch({ type: "removed", id: removingId });
      },
      (error: unknown) => {
        if (!cancelled)
          dispatch({ type: "requestFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [removingId]);

  const [tracking, trackingDispatch] = useReducer(
    trackingReducer,
    initialTrackingState,
  );
  // The default date follows the first handle, so reload when handles change.
  const accountCount = state.status === "ready" ? state.accounts.length : -1;
  const seenCount = useRef(-1);
  useEffect(() => {
    const before = seenCount.current;
    seenCount.current = accountCount;
    if (before >= 0 && accountCount !== before)
      trackingDispatch({ type: "reload" });
  }, [accountCount]);

  useEffect(() => {
    if (tracking.status !== "loading") return;
    let cancelled = false;
    getSettings().then(
      (settings) => {
        if (!cancelled) trackingDispatch({ type: "loaded", settings });
      },
      (error: unknown) => {
        if (!cancelled)
          trackingDispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [tracking.status]);

  const savingDate = tracking.status === "ready" ? tracking.saving : null;
  useEffect(() => {
    if (savingDate === null) return;
    let cancelled = false;
    setTrackFailuresSince(savingDate.date).then(
      (settings) => {
        if (!cancelled) trackingDispatch({ type: "saved", settings });
      },
      (error: unknown) => {
        if (!cancelled)
          trackingDispatch({ type: "saveFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [savingDate]);

  const [cap, capDispatch] = useReducer(capReducer, initialCapState);
  useEffect(() => {
    if (cap.status !== "loading") return;
    let cancelled = false;
    getSettings().then(
      (settings) => {
        if (!cancelled) capDispatch({ type: "loaded", settings });
      },
      (error: unknown) => {
        if (!cancelled)
          capDispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [cap.status]);

  const savingCap = cap.status === "ready" ? cap.saving : null;
  useEffect(() => {
    if (savingCap === null) return;
    let cancelled = false;
    setDailyCap(savingCap).then(
      (settings) => {
        if (!cancelled) capDispatch({ type: "saved", settings });
      },
      (error: unknown) => {
        if (!cancelled)
          capDispatch({ type: "saveFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [savingCap]);

  const [level, levelDispatch] = useReducer(levelReducer, initialLevelState);
  useEffect(() => {
    if (level.status !== "loading") return;
    let cancelled = false;
    Promise.all([getSettings(), workedOutLevel()]).then(
      ([settings, inferred]) => {
        if (!cancelled) levelDispatch({ type: "loaded", settings, inferred });
      },
      (error: unknown) => {
        if (!cancelled)
          levelDispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [level.status]);

  // A sync can change the worked-out level; refresh the placeholder only.
  useEffect(() => {
    if (dataVersion === 0) return;
    let cancelled = false;
    workedOutLevel().then((inferred) => {
      if (!cancelled) levelDispatch({ type: "inferredRefreshed", inferred });
    });
    return () => {
      cancelled = true;
    };
  }, [dataVersion]);

  const savingLevel = level.status === "ready" ? level.saving : null;
  useEffect(() => {
    if (savingLevel === null) return;
    let cancelled = false;
    setLevelOverride(savingLevel.level)
      .then((settings) =>
        workedOutLevel().then((inferred) => ({ settings, inferred })),
      )
      .then(
        ({ settings, inferred }) => {
          if (!cancelled) levelDispatch({ type: "saved", settings, inferred });
        },
        (error: unknown) => {
          if (!cancelled)
            levelDispatch({ type: "saveFailed", error: toApiError(error) });
        },
      );
    return () => {
      cancelled = true;
    };
  }, [savingLevel]);

  const [practice, practiceDispatch] = useReducer(
    practiceSettingsReducer,
    initialPracticeSettingsState,
  );
  useEffect(() => {
    if (practice.status !== "loading") return;
    let cancelled = false;
    Promise.all([getSettings(), practiceStatus()]).then(
      ([settings, status]) => {
        if (!cancelled)
          practiceDispatch({ type: "loaded", settings, practice: status });
      },
      (error: unknown) => {
        if (!cancelled)
          practiceDispatch({ type: "loadFailed", error: toApiError(error) });
      },
    );
    return () => {
      cancelled = true;
    };
  }, [practice.status]);

  const savingPractice = practice.status === "ready" ? practice.saving : null;
  useEffect(() => {
    if (savingPractice === null) return;
    let cancelled = false;
    const save =
      savingPractice.field === "root"
        ? setSolutionsRoot(savingPractice.path)
        : setListenerPort(savingPractice.port);
    // The status is read after the save: a new port restarts the listener.
    save
      .then((settings) =>
        practiceStatus().then((status) => ({ settings, status })),
      )
      .then(
        ({ settings, status }) => {
          if (!cancelled)
            practiceDispatch({ type: "saved", settings, practice: status });
        },
        (error: unknown) => {
          if (!cancelled)
            practiceDispatch({ type: "saveFailed", error: toApiError(error) });
        },
      );
    return () => {
      cancelled = true;
    };
  }, [savingPractice]);

  function submitCap(event: FormEvent) {
    event.preventDefault();
    capDispatch({ type: "saveRequested" });
  }

  function submitTracking(event: FormEvent) {
    event.preventDefault();
    trackingDispatch({ type: "saveRequested" });
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    dispatch({ type: "addRequested" });
  }

  const now = new Date();
  return (
    <div className="settings-page">
      <h1>Settings</h1>
      <Card title="Codeforces handles">
        {state.status === "loading" && (
          <Spinner label="Loading handles…" showLabel />
        )}
        {state.status === "failed" && (
          <p role="alert" className="settings-page__error">
            Could not load handles: {state.error.message}
          </p>
        )}
        {state.status === "ready" && (
          <div className="settings-page__accounts">
            {state.accounts.length === 0 ? (
              <p className="settings-page__muted">
                Add your handle to sync your submissions.
              </p>
            ) : (
              <ul className="settings-page__list" aria-label="Handles">
                {state.accounts.map((account) => (
                  <li key={account.id} className="settings-page__account">
                    <span className="settings-page__handle">
                      {account.handle}
                    </span>
                    <span className="settings-page__muted">
                      {account.lastError
                        ? `Last sync failed: ${account.lastError}`
                        : account.lastSuccessAt
                          ? `Synced ${ago(account.lastSuccessAt, now)}`
                          : "Not synced yet"}
                    </span>
                    <Button
                      size="sm"
                      variant="ghost"
                      disabled={
                        state.removingId !== null || state.adding !== null
                      }
                      onClick={() =>
                        dispatch({ type: "removeRequested", id: account.id })
                      }
                      aria-label={`Remove ${account.handle}`}
                    >
                      Remove
                    </Button>
                  </li>
                ))}
              </ul>
            )}
            <form className="settings-page__form" onSubmit={submit}>
              <Input
                label="Codeforces handle"
                value={state.draft}
                onChange={(e) =>
                  dispatch({ type: "draftChanged", draft: e.target.value })
                }
                error={
                  state.error?.field === "handle"
                    ? state.error.message
                    : undefined
                }
                help="Checked on Codeforces before it is added."
                autoComplete="off"
                spellCheck={false}
              />
              <Button
                type="submit"
                variant="primary"
                disabled={state.adding !== null}
              >
                {state.adding !== null ? "Checking…" : "Add"}
              </Button>
            </form>
            {state.error && state.error.field !== "handle" && (
              <p role="alert" className="settings-page__error">
                {state.error.message}
              </p>
            )}
          </div>
        )}
      </Card>
      <Card title="Reviews">
        {cap.status === "ready" && (
          <form className="settings-page__form" onSubmit={submitCap}>
            <Input
              type="number"
              label="Daily review cap"
              value={cap.draft}
              onChange={(e) =>
                capDispatch({ type: "draftChanged", draft: e.target.value })
              }
              error={
                cap.error?.kind === "validation" &&
                cap.error.field === "dailyCap"
                  ? cap.error.message
                  : undefined
              }
              help="Reviews shown per day on Today, from 1 to 20."
            />
            <Button
              type="submit"
              variant="primary"
              disabled={cap.saving !== null}
              aria-label="Save daily cap"
            >
              Save
            </Button>
          </form>
        )}
        {cap.status === "ready" &&
          cap.error &&
          !(
            cap.error.kind === "validation" && cap.error.field === "dailyCap"
          ) && (
            <p role="alert" className="settings-page__error">
              {cap.error.message}
            </p>
          )}
        {cap.status === "failed" && (
          <p role="alert" className="settings-page__error">
            Could not load the daily cap: {cap.error.message}
          </p>
        )}
        {tracking.status === "loading" && (
          <Spinner label="Loading settings…" showLabel />
        )}
        {tracking.status === "failed" && (
          <p role="alert" className="settings-page__error">
            Could not load settings: {tracking.error.message}
          </p>
        )}
        {tracking.status === "ready" && (
          <form className="settings-page__form" onSubmit={submitTracking}>
            <Input
              type="date"
              label="Track failures since"
              value={tracking.draft}
              onChange={(e) =>
                trackingDispatch({
                  type: "draftChanged",
                  draft: e.target.value,
                })
              }
              error={tracking.error ? tracking.error.message : undefined}
              help={
                tracking.settings.trackFailuresSince === null
                  ? "Default: 30 days before you added your first handle. Older failures stay in Problems but are not reviewed."
                  : "Older failures stay in Problems but are not reviewed."
              }
            />
            <Button
              type="submit"
              variant="primary"
              disabled={tracking.saving !== null || !isDirty(tracking)}
              aria-label="Save tracking date"
            >
              Save
            </Button>
            <Button
              type="button"
              variant="ghost"
              disabled={
                tracking.saving !== null ||
                tracking.settings.trackFailuresSince === null
              }
              onClick={() => trackingDispatch({ type: "resetRequested" })}
            >
              Reset
            </Button>
          </form>
        )}
      </Card>
      <Card title="Level">
        {level.status === "loading" && (
          <Spinner label="Loading level…" showLabel />
        )}
        {level.status === "failed" && (
          <p role="alert" className="settings-page__error">
            Could not load your level: {level.error.message}
          </p>
        )}
        {level.status === "ready" && (
          <form
            className="settings-page__form"
            onSubmit={(event) => {
              event.preventDefault();
              levelDispatch({ type: "saveRequested" });
            }}
          >
            <Input
              inputMode="numeric"
              label="Your level"
              value={level.draft}
              placeholder={
                level.inferred === null
                  ? undefined
                  : String(Math.round(level.inferred))
              }
              onChange={(e) =>
                levelDispatch({ type: "draftChanged", draft: e.target.value })
              }
              error={
                level.error?.field === "levelOverride"
                  ? level.error.message
                  : undefined
              }
              help="Topics compares each topic with this. Leave it empty to use the level worked out from your first attempts, shown in the field. A Codeforces rating from 0 to 4000 also works."
              autoComplete="off"
            />
            <Button
              type="submit"
              variant="primary"
              disabled={level.saving !== null || !isLevelDirty(level)}
              aria-label="Save your level"
            >
              Save
            </Button>
          </form>
        )}
        {level.status === "ready" &&
          level.error &&
          level.error.field !== "levelOverride" && (
            <p role="alert" className="settings-page__error">
              {level.error.message}
            </p>
          )}
      </Card>
      <Card title="Practice">
        {practice.status === "loading" && (
          <Spinner label="Loading practice settings…" showLabel />
        )}
        {practice.status === "failed" && (
          <p role="alert" className="settings-page__error">
            Could not load practice settings: {practice.error.message}
          </p>
        )}
        {practice.status === "ready" && (
          <div className="settings-page__accounts">
            <form
              className="settings-page__form"
              onSubmit={(event) => {
                event.preventDefault();
                practiceDispatch({ type: "saveRootRequested" });
              }}
            >
              <Input
                label="Solutions folder"
                value={practice.rootDraft}
                placeholder={practice.practice.solutionsRoot}
                onChange={(e) =>
                  practiceDispatch({
                    type: "rootDraftChanged",
                    draft: e.target.value,
                  })
                }
                error={
                  practice.error?.field === "root"
                    ? practice.error.message
                    : undefined
                }
                help={`New Solution folders go in ${practice.practice.solutionsRoot}. Existing folders stay where they are.`}
                autoComplete="off"
                spellCheck={false}
              />
              <Button
                type="submit"
                variant="primary"
                disabled={practice.saving !== null || !isRootDirty(practice)}
                aria-label="Save solutions folder"
              >
                Save
              </Button>
              <Button
                type="button"
                variant="ghost"
                disabled={
                  practice.saving !== null ||
                  practice.settings.solutionsRoot === null
                }
                onClick={() => practiceDispatch({ type: "resetRootRequested" })}
                aria-label="Reset solutions folder"
              >
                Reset
              </Button>
            </form>
            <form
              className="settings-page__form"
              onSubmit={(event) => {
                event.preventDefault();
                practiceDispatch({ type: "savePortRequested" });
              }}
            >
              <Input
                label="Listener port"
                inputMode="numeric"
                value={practice.portDraft}
                onChange={(e) =>
                  practiceDispatch({
                    type: "portDraftChanged",
                    draft: e.target.value,
                  })
                }
                error={
                  practice.error?.field === "port"
                    ? practice.error.message
                    : undefined
                }
                help="Competitive Companion sends problems to 127.0.0.1 on this port, from 1024 to 65535. Saving restarts the listener."
                autoComplete="off"
              />
              <Button
                type="submit"
                variant="primary"
                disabled={practice.saving !== null || !isPortDirty(practice)}
                aria-label="Save listener port"
              >
                Save
              </Button>
            </form>
            <p className="settings-page__muted">
              {listenerText(practice.practice.listener)}
            </p>
            <p className="settings-page__muted">
              {zedText(practice.practice.zed)}
            </p>
            <p className="settings-page__muted">
              {jdkText(practice.practice.jdk)}
            </p>
            {practice.error && practice.error.field === null && (
              <p role="alert" className="settings-page__error">
                {practice.error.message}
              </p>
            )}
          </div>
        )}
      </Card>
      <section
        className="settings-page__about"
        aria-labelledby="settings-about"
      >
        <h2 id="settings-about">About</h2>
        <HealthCard />
      </section>
    </div>
  );
}
