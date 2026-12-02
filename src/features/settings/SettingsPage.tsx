import { useEffect, useReducer, useRef, type FormEvent } from "react";
import {
  addAccount,
  getSettings,
  listAccounts,
  removeAccount,
  setDailyCap,
  setTrackFailuresSince,
  toApiError,
} from "../../lib/api";
import { ago } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { Input } from "../../ui/Input/Input";
import { Spinner } from "../../ui/Spinner/Spinner";
import { HealthCard } from "../health/HealthCard";
import { accountsReducer, initialAccountsState } from "./accountsMachine";
import { capReducer, initialCapState } from "./capMachine";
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
