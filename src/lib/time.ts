// Pure date formatting for the screens. Day counts use the local calendar day.

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

function localDayNumber(date: Date): number {
  return Math.floor(
    (date.getTime() - date.getTimezoneOffset() * MINUTE) / (24 * HOUR),
  );
}

/** Calendar days from `now` to `iso`: 0 today, 1 tomorrow, -1 yesterday. */
export function daysFrom(iso: string, now: Date): number {
  return localDayNumber(new Date(iso)) - localDayNumber(now);
}

function plural(n: number, word: string): string {
  return `${n} ${word}${n === 1 ? "" : "s"}`;
}

/** "Due today", "Due tomorrow", "Due in 5 days", "Overdue by 2 days". */
export function dueLabel(iso: string, now: Date): string {
  const days = daysFrom(iso, now);
  if (days === 0) return "Due today";
  if (days === 1) return "Due tomorrow";
  if (days > 1) return `Due in ${plural(days, "day")}`;
  return `Overdue by ${plural(-days, "day")}`;
}

/** "just now", "5 min ago", "3 h ago", "yesterday", "4 days ago". */
export function ago(iso: string, now: Date): string {
  const ms = now.getTime() - new Date(iso).getTime();
  if (ms < MINUTE) return "just now";
  if (ms < HOUR) return `${Math.floor(ms / MINUTE)} min ago`;
  if (ms < 24 * HOUR) return `${Math.floor(ms / HOUR)} h ago`;
  const days = -daysFrom(iso, now);
  if (days <= 1) return "yesterday";
  return `${days} days ago`;
}
