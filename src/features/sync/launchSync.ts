import type { Account } from "../../lib/api";

/** How old the newest successful sync may be before launch starts another. */
export const STALE_AFTER_MS = 15 * 60 * 1000;

/** Whether the app should sync on launch: an account never synced, or the newest sync is over 15 minutes old. No accounts means no sync. */
export function shouldSyncOnLaunch(
  accounts: Pick<Account, "lastSuccessAt">[],
  nowMs: number,
): boolean {
  if (accounts.length === 0) return false;
  if (accounts.some((a) => a.lastSuccessAt === null)) return true;
  const newest = Math.max(
    ...accounts.map((a) => Date.parse(a.lastSuccessAt as string)),
  );
  return nowMs - newest > STALE_AFTER_MS;
}
