import { useEffect, useReducer, type FormEvent } from "react";
import {
  addAccount,
  listAccounts,
  removeAccount,
  toApiError,
} from "../../lib/api";
import { ago } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { Card } from "../../ui/Card/Card";
import { Input } from "../../ui/Input/Input";
import { Spinner } from "../../ui/Spinner/Spinner";
import { HealthCard } from "../health/HealthCard";
import { accountsReducer, initialAccountsState } from "./accountsMachine";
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
