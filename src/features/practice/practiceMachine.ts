// Pure state for the Practice screen. No React, no I/O.
import type {
  ApiError,
  Folder,
  JdkStatus,
  ListenerStatus,
  RunReport,
  TestStatus,
  ZedStatus,
} from "../../lib/api";

export type PracticeState =
  | {
      status: "loading";
      /** The latest folder received while loading; selected once the list arrives. */
      received: Folder | null;
      message: string | null;
    }
  | { status: "failed"; error: ApiError }
  | {
      status: "ready";
      /** Newest first. */
      folders: Folder[];
      selectedId: number | null;
      listener: ListenerStatus;
      /** The folder being opened in Zed, while the request is in flight. */
      opening: number | null;
      /** The folder whose problem page is being opened on the judge. */
      openingJudge: number | null;
      /** The folder whose tests are running, while the request is in flight. */
      running: number | null;
      /** The latest Local run report per folder id, kept for this launch only. */
      reports: Record<number, RunReport>;
      /** The summary of the newest run, for the live region. Switching folders leaves it alone. */
      announcement: string;
      /** Why the last received problem got no folder, or why Zed did not open. */
      message: string | null;
    };

export type PracticeEvent =
  | { type: "loaded"; folders: Folder[]; listener: ListenerStatus }
  | { type: "loadFailed"; error: ApiError }
  | { type: "reload" }
  | { type: "received"; folder: Folder }
  | { type: "rejected"; message: string }
  | { type: "selected"; id: number }
  | { type: "openRequested" }
  | { type: "opened" }
  | { type: "openFailed"; error: ApiError }
  | { type: "judgeRequested" }
  | { type: "judgeOpened" }
  | { type: "judgeFailed"; error: ApiError }
  | { type: "runRequested" }
  | { type: "runFinished"; folderId: number; report: RunReport }
  | { type: "runFailed"; error: ApiError }
  /** A report pushed by `practice://run`; always newer than what is held. */
  | { type: "reportReceived"; folderId: number; report: RunReport }
  /** A report fetched with the folder; ignored when a newer one is held. */
  | { type: "reportLoaded"; folderId: number; report: RunReport }
  | { type: "messageDismissed" };

export const initialPracticeState: PracticeState = {
  status: "loading",
  received: null,
  message: null,
};

/** Puts the folder in the list (kept in place when already there). */
function withFolder(folders: Folder[], folder: Folder): Folder[] {
  return folders.some((f) => f.id === folder.id)
    ? folders.map((f) => (f.id === folder.id ? folder : f))
    : [folder, ...folders];
}

export function practiceReducer(
  state: PracticeState,
  event: PracticeEvent,
): PracticeState {
  switch (state.status) {
    case "loading":
      switch (event.type) {
        case "loaded": {
          const folders = state.received
            ? withFolder(event.folders, state.received)
            : event.folders;
          return {
            status: "ready",
            folders,
            selectedId: state.received?.id ?? folders[0]?.id ?? null,
            listener: event.listener,
            opening: null,
            openingJudge: null,
            running: null,
            reports: {},
            announcement: "",
            message: state.message,
          };
        }
        case "loadFailed":
          return { status: "failed", error: event.error };
        case "received":
          return { ...state, received: event.folder, message: null };
        case "rejected":
          return { ...state, message: event.message };
        default:
          return state;
      }
    case "failed":
      return event.type === "reload"
        ? { status: "loading", received: null, message: null }
        : state;
    case "ready":
      switch (event.type) {
        case "received":
          return {
            ...state,
            folders: withFolder(state.folders, event.folder),
            selectedId: event.folder.id,
            message: null,
          };
        case "rejected":
          return { ...state, message: event.message };
        case "selected":
          return state.folders.some((f) => f.id === event.id)
            ? { ...state, selectedId: event.id }
            : state;
        case "openRequested":
          return state.selectedId === null || state.opening !== null
            ? state
            : { ...state, opening: state.selectedId, message: null };
        case "opened":
          return { ...state, opening: null };
        case "openFailed":
          return { ...state, opening: null, message: event.error.message };
        case "judgeRequested":
          return state.selectedId === null || state.openingJudge !== null
            ? state
            : { ...state, openingJudge: state.selectedId, message: null };
        case "judgeOpened":
          return { ...state, openingJudge: null };
        case "judgeFailed":
          return {
            ...state,
            openingJudge: null,
            message: event.error.message,
          };
        case "runRequested":
          return state.selectedId === null || state.running !== null
            ? state
            : { ...state, running: state.selectedId, message: null };
        case "runFinished":
          return {
            ...state,
            running: null,
            reports: { ...state.reports, [event.folderId]: event.report },
            announcement: reportSummary(event.report),
          };
        case "runFailed":
          return { ...state, running: null, message: event.error.message };
        case "reportReceived":
          return {
            ...state,
            reports: { ...state.reports, [event.folderId]: event.report },
            announcement: reportSummary(event.report),
          };
        case "reportLoaded":
          return event.folderId in state.reports
            ? state
            : {
                ...state,
                reports: { ...state.reports, [event.folderId]: event.report },
              };
        case "messageDismissed":
          return { ...state, message: null };
        case "reload":
          return { status: "loading", received: null, message: null };
        default:
          return state;
      }
  }
}

/** One line for Zed, for Settings. */
export function zedText(zed: ZedStatus): string {
  return zed.found && zed.path
    ? `Zed found: ${zed.path}`
    : "Zed not found. Install Zed, or add its folder to PATH.";
}

/** One line for the listener, shared by Practice and Settings. */
export function listenerText(listener: ListenerStatus): string {
  switch (listener.state) {
    case "listening":
      return `Listening on 127.0.0.1:${listener.port}`;
    case "portInUse":
      return `Port ${listener.port} in use. Another program holds it; pick a different port in Settings.`;
    case "stopped":
      return "Not listening";
  }
}

/** One line for the JDK, for Settings. */
export function jdkText(jdk: JdkStatus): string {
  return jdk.found && jdk.version
    ? `JDK ${jdk.version} found${jdk.path ? `: ${jdk.path}` : ""}`
    : "No JDK 21 or newer found. Set JAVA_HOME, or add javac and java to PATH.";
}

export const TEST_STATUS_LABEL: Record<TestStatus, string> = {
  pass: "Pass",
  slow: "Slow",
  fail: "Fail",
  runtimeError: "Runtime error",
  timeout: "Timeout",
  noExpected: "No expected output",
};

/** The sentence announced in the live region when a report arrives. */
export function reportSummary(report: RunReport): string {
  switch (report.kind) {
    case "compileError":
      return "Compile error.";
    case "runsDisabled":
      return `Local runs are off: ${report.reason}.`;
    case "results": {
      const total = report.results.length;
      if (total === 0) return "No tests found in the folder.";
      const count = (status: TestStatus) =>
        report.results.filter((r) => r.status === status).length;
      const slow = count("slow");
      return `${count("pass")} of ${total} ${total === 1 ? "test" : "tests"} passed${
        slow > 0 ? `, ${slow} slow` : ""
      }.`;
    }
  }
}
