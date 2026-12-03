import { ago } from "../../lib/time";
import { Button } from "../../ui/Button/Button";
import { Icon } from "../../ui/Icon/Icon";
import { Spinner } from "../../ui/Spinner/Spinner";
import { isSyncing, type SyncState } from "./syncMachine";
import "./SyncIndicator.css";

export type SyncIndicatorProps = {
  state: SyncState;
  onSync: () => void;
  now?: Date;
};

export function SyncIndicator({
  state,
  onSync,
  now = new Date(),
}: SyncIndicatorProps) {
  const syncing = isSyncing(state);
  const status = state.status;
  const errors = [
    ...(status?.errors ?? []),
    ...(state.error ? [state.error.message] : []),
  ];

  return (
    <div className="sync-indicator">
      {syncing ? (
        <Spinner
          label={
            status?.running
              ? `Syncing… ${status.fetched} fetched`
              : "Starting sync…"
          }
          showLabel
          size="sm"
        />
      ) : (
        <p className="sync-indicator__line" role="status">
          {status?.lastFinishedAt
            ? `Synced ${ago(status.lastFinishedAt, now)}`
            : "Not synced yet"}
          {status?.lastFinishedAt && status.inserted > 0
            ? ` · ${status.inserted} new`
            : ""}
        </p>
      )}
      {!syncing && errors.length > 0 && (
        <ul className="sync-indicator__errors" role="alert">
          {errors.map((message) => (
            <li key={message}>Sync failed: {message}</li>
          ))}
        </ul>
      )}
      {!syncing && (status?.warnings.length ?? 0) > 0 && (
        <ul className="sync-indicator__warnings">
          {status?.warnings.map((message) => (
            <li key={message}>{message}</li>
          ))}
        </ul>
      )}
      <Button size="sm" disabled={syncing} onClick={onSync}>
        <Icon name="refresh" size={12} />
        Sync now
      </Button>
    </div>
  );
}
