// Typed wrappers around Tauri commands. The only file that imports Tauri.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Health = {
  appliedMigrations: number;
};

/**
 * Drift guard: mirrors `ErrorKind` in `src-tauri/src/error.rs`. The Rust test
 * `serialises_the_exact_kind_list` and the test in `api.test.ts` assert the
 * same list; change all four together.
 */
export const API_ERROR_KINDS = [
  "databaseUnavailable",
  "database",
  "validation",
  "notFound",
  "network",
  "rateLimited",
  "upstream",
  "toolMissing",
  "cancelled",
  "internal",
] as const;

export type ApiErrorKind = (typeof API_ERROR_KINDS)[number] | "unknown";

export type ApiError = {
  kind: ApiErrorKind;
  message: string;
  field?: string;
};

function isListedKind(kind: unknown): kind is (typeof API_ERROR_KINDS)[number] {
  return API_ERROR_KINDS.some((listed) => listed === kind);
}

/** Normalises any rejection into an ApiError. Idempotent. */
export function toApiError(error: unknown): ApiError {
  if (
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    "message" in error &&
    typeof error.message === "string"
  ) {
    const kind = isListedKind(error.kind) ? error.kind : "unknown";
    const result: ApiError = { kind, message: error.message };
    if ("field" in error && typeof error.field === "string") {
      result.field = error.field;
    }
    return result;
  }
  return { kind: "unknown", message: String(error) };
}

async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toApiError(error);
  }
}

/** Database health: number of applied migrations. Rejects with an ApiError. */
export function health(): Promise<Health> {
  return call<Health>("health");
}

export type Account = {
  id: number;
  judge: string;
  handle: string;
  createdAt: string;
  lastSuccessAt: string | null;
  lastError: string | null;
};

export type Settings = {
  dailyCap: number;
  struggleThreshold: number;
  sessionGapSecs: number;
  /** The chosen "track failures since" date (ISO UTC), or null for the default. */
  trackFailuresSince: string | null;
  /** The date in force; null while there is no handle, meaning no cutoff. */
  effectiveTrackFailuresSince: string | null;
  /** The chosen Solution folder root, or null for `<Documents>\Kintsugi Solutions`. */
  solutionsRoot: string | null;
  /** Port of the Competitive Companion listener on 127.0.0.1, 1024 to 65535. */
  listenerPort: number;
  /** The owner's own overall level, 0 to 4000, or null to use the worked-out one. */
  levelOverride: number | null;
};

export type SyncStatus = {
  /** Grows with every change; drop events older than the state you hold. */
  seq: number;
  running: boolean;
  fetched: number;
  inserted: number;
  lastFinishedAt: string | null;
  errors: string[];
  /** Problems that did not fail a sync, such as a failed catalogue refresh. */
  warnings: string[];
};

export type StartSync = { alreadyRunning: boolean };

export type ProblemStatus =
  "attempted" | "solved" | "broken" | "repaired" | "mastered" | "retired";

export type ProblemSummary = {
  id: number;
  judge: string;
  externalId: string;
  name: string;
  url: string | null;
  rating: number | null;
  status: ProblemStatus;
  everRepaired: boolean;
  submissions: number;
  lastSubmittedAt: string | null;
  dueAt: string | null;
  /** 1-based review number on the ladder, while one is scheduled. */
  reviewStep: number | null;
  /** Topics from the catalogue tags, sorted. Empty off the catalogue. */
  topics: string[];
};

export type SubmissionVerdict =
  | "accepted"
  | "wrong"
  | "time"
  | "memory"
  | "runtime"
  | "compile"
  | "pending"
  | "other";

export type SubmissionRow = {
  id: number;
  verdict: SubmissionVerdict;
  rawVerdict: string | null;
  language: string | null;
  submittedAt: string;
  timeMs: number | null;
  memoryBytes: number | null;
};

/** One owner action. "I read the editorial" is `failed` with reason `editorial`. */
export type ActionRow = {
  kind: Exclude<OwnerAction, "editorial">;
  reason: "editorial" | null;
  createdAt: string;
};

export type ProblemDetail = {
  problem: ProblemSummary;
  /** Newest first. */
  submissions: SubmissionRow[];
  /** The owner's own actions, newest first. */
  actions: ActionRow[];
  /** The Solution folder for this problem, when the owner started one. */
  folder: Folder | null;
};

/** A catalogue problem the owner has not submitted. */
export type Suggestion = {
  judge: string;
  externalId: string;
  name: string;
  rating: number;
  solvedCount: number;
  /** The problem's page on its judge. */
  url: string;
  /** A Solution folder exists for it. */
  started: boolean;
};

export type TodayQueue = {
  items: ProblemSummary[];
  more: number;
  doneToday: number;
  dailyCap: number;
  /** Not part of the queue or the daily cap. */
  suggestions: Suggestion[];
  /** When the problem list was last fetched; null if never. */
  catalogueFetchedAt: string | null;
};

export type TopicRow = {
  topic: string;
  level: number;
  se: number;
  /** Problems behind the estimate. */
  n: number;
  nEff: number;
  /** Overall level minus this topic's level. */
  gap: number;
  weak: boolean;
  enoughData: boolean;
};

export type RatingBand = {
  /** First rating in the band, e.g. 1000 for 1000-1199. */
  low: number;
  high: number;
  /** First attempts in the band. */
  n: number;
  /** Of those, solved cleanly. */
  clean: number;
  cleanRate: number;
  /** 95% Wilson lower bound of the clean rate. */
  lowerBound: number;
};

/** Problems to practice for one weak topic. */
export type PracticeNext = {
  topic: string;
  /** At most 3; empty when the catalogue has no match. */
  problems: Suggestion[];
};

export type TopicReport = {
  /** The level in force: the override if set, else the worked-out one. */
  level: number;
  levelSource: "inferred" | "override";
  /** The level worked out from first attempts, even while overridden. */
  inferredLevel: number;
  /** Weakest first; topics without enough data last. */
  topics: TopicRow[];
  /** Lowest band first; bands without attempts are omitted. */
  bands: RatingBand[];
  /** Start of the highest band with a lower bound of at least 0.5; null if none. */
  comfortCeiling: number | null;
  /** For the 2 weakest Weak topics. */
  practiceNext: PracticeNext[];
  leftOut: { unrated: number; notInCatalogue: number; otherJudge: number };
  /** Distinct tags with no topic, over attempted, rated, catalogued Codeforces problems. */
  unmappedTags: number;
  /** When the problem list was last fetched; null if never. */
  catalogueFetchedAt: string | null;
};

export type OwnerAction =
  "solved" | "failed" | "skip" | "unskip" | "snooze" | "editorial";

/** The local UTC offset in seconds east of UTC, as the review commands expect. */
export function utcOffsetSecs(date: Date = new Date()): number {
  return -date.getTimezoneOffset() * 60;
}

export function listAccounts(): Promise<Account[]> {
  return call<Account[]>("list_accounts");
}

/** Checks the handle on Codeforces first; a bad handle is a validation error on `handle`. */
export function addAccount(handle: string): Promise<Account> {
  return call<Account>("add_account", { handle });
}

export function removeAccount(id: number): Promise<void> {
  return call<void>("remove_account", { id });
}

export function getSettings(): Promise<Settings> {
  return call<Settings>("get_settings");
}

export function setDailyCap(cap: number): Promise<Settings> {
  return call<Settings>("set_daily_cap", { cap });
}

/** Sets the overall level (0 to 4000), or clears it with null. */
export function setLevelOverride(level: number | null): Promise<Settings> {
  return call<Settings>("set_level_override", { level });
}

/** Sets the date (`YYYY-MM-DD`), or restores the default with null. */
export function setTrackFailuresSince(date: string | null): Promise<Settings> {
  return call<Settings>("set_track_failures_since", { date });
}

export function syncStatus(): Promise<SyncStatus> {
  return call<SyncStatus>("sync_status");
}

/** Starts a background sync of every account; progress arrives through onSyncStatus. */
export function startSync(): Promise<StartSync> {
  return call<StartSync>("start_sync");
}

/** Calls `handler` on every sync status change. Resolves to an unsubscribe function. */
export function onSyncStatus(
  handler: (status: SyncStatus) => void,
): Promise<() => void> {
  return listen<SyncStatus>("sync://status", (event) => handler(event.payload));
}

export function listProblems(): Promise<ProblemSummary[]> {
  return call<ProblemSummary[]>("list_problems");
}

/** A missing problem rejects with a `notFound` error. */
export function getProblem(id: number): Promise<ProblemDetail> {
  return call<ProblemDetail>("get_problem", { id });
}

export function todayQueue(): Promise<TodayQueue> {
  return call<TodayQueue>("today_queue", { utcOffsetSecs: utcOffsetSecs() });
}

export function getTopicReport(): Promise<TopicReport> {
  return call<TopicReport>("get_topic_report");
}

export function recordAction(
  problemId: number,
  action: OwnerAction,
): Promise<void> {
  return call<void>("record_action", {
    problemId,
    action,
    utcOffsetSecs: utcOffsetSecs(),
  });
}

/** A Solution folder: the code and Sample tests for one problem. */
export type Folder = {
  id: number;
  judge: string;
  externalId: string;
  name: string;
  url: string;
  path: string;
  sourceFile: string;
  timeLimitMs: number | null;
  memoryLimitMb: number | null;
  interactive: boolean;
  inputKind: string;
  outputKind: string;
  /** Why local runs are off for this problem, or null when they are on. */
  runsOffReason: string | null;
  createdAt: string;
};

export type ListenerStatus =
  | { state: "listening"; port: number }
  | { state: "portInUse"; port: number }
  | { state: "stopped" };

export type PracticeStatus = {
  listener: ListenerStatus;
  /** The folder root in force: the chosen one, else the default. */
  solutionsRoot: string;
  zed: ZedStatus;
  jdk: JdkStatus;
};

/** Whether a JDK 21 or newer was found (JAVA_HOME, then PATH), and its version. */
export type JdkStatus = {
  found: boolean;
  version: string | null;
  path: string | null;
};

export type TestStatus =
  "pass" | "slow" | "fail" | "runtimeError" | "timeout" | "noExpected";

/** One Sample test's result. `expected` is null when the `.out` file is missing. */
export type TestResult = {
  number: number;
  status: TestStatus;
  input: string;
  expected: string | null;
  actual: string;
  stderr: string;
  elapsedMs: number;
};

/** What a Local run of one folder produced. */
export type RunReport =
  | { kind: "compileError"; output: string }
  | { kind: "results"; results: TestResult[] }
  | { kind: "runsDisabled"; reason: string };

/** A folder and its latest report; the report lives in memory for this launch. */
export type FolderDetail = { folder: Folder; report: RunReport | null };

/** Payload of `practice://run`. */
export type FolderReport = { folderId: number; report: RunReport };

/** Whether Zed was found on PATH or in its default install folder. */
export type ZedStatus = {
  found: boolean;
  path: string | null;
};

/**
 * Opens the folder and its source file in Zed and returns at once. Rejects
 * with `toolMissing` when Zed is not installed.
 */
export function openInZed(folderId: number): Promise<void> {
  return call<void>("open_in_zed", { folderId });
}

/**
 * Opens the problem's page on its judge in the browser. Rust builds the URL;
 * only the judge and the problem id are passed.
 */
export function openProblemPage(
  judge: string,
  externalId: string,
): Promise<void> {
  return call<void>("open_problem_page", { judge, externalId });
}

export function practiceStatus(): Promise<PracticeStatus> {
  return call<PracticeStatus>("practice_status");
}

/** Every Solution folder, newest first. */
export function listFolders(): Promise<Folder[]> {
  return call<Folder[]>("list_folders");
}

/** One folder with its latest Local run report, or a null report if none ran yet. */
export function getFolder(id: number): Promise<FolderDetail> {
  return call<FolderDetail>("get_folder", { id });
}

/**
 * Compiles the folder's source and runs every Sample test. Rejects with
 * `toolMissing` when no JDK 21 or newer is found. Never changes a problem's state.
 */
export function runTests(folderId: number): Promise<RunReport> {
  return call<RunReport>("run_tests", { folderId });
}

/** Sets where new Solution folders go (a full path), or restores the default with null. */
export function setSolutionsRoot(path: string | null): Promise<Settings> {
  return call<Settings>("set_solutions_root", { path });
}

/** Saves the port and restarts the listener on it. */
export function setListenerPort(port: number): Promise<Settings> {
  return call<Settings>("set_listener_port", { port });
}

/** Calls `handler` when a Solution folder was created or reused. */
export function onPracticeReceived(
  handler: (folder: Folder) => void,
): Promise<() => void> {
  return listen<Folder>("practice://received", (event) =>
    handler(event.payload),
  );
}

/** Calls `handler` when a folder has a new Local run report. */
export function onPracticeRun(
  handler: (report: FolderReport) => void,
): Promise<() => void> {
  return listen<FolderReport>("practice://run", (event) =>
    handler(event.payload),
  );
}

/** Calls `handler` with a message when a problem could not become a folder. */
export function onPracticeRejected(
  handler: (message: string) => void,
): Promise<() => void> {
  return listen<string>("practice://rejected", (event) =>
    handler(event.payload),
  );
}
