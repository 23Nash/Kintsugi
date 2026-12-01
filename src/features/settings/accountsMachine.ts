// Pure state machine for the handles list in Settings. No React, no I/O.
import type { Account, ApiError } from "../../lib/api";

export type Ready = {
  status: "ready";
  accounts: Account[];
  draft: string;
  /** The handle being checked and added, while the request runs. */
  adding: string | null;
  removingId: number | null;
  error: ApiError | null;
};

export type AccountsState =
  { status: "loading" } | { status: "failed"; error: ApiError } | Ready;

export type AccountsEvent =
  | { type: "loaded"; accounts: Account[] }
  | { type: "loadFailed"; error: ApiError }
  | { type: "reload" }
  | { type: "draftChanged"; draft: string }
  | { type: "addRequested" }
  | { type: "added"; account: Account }
  | { type: "removeRequested"; id: number }
  | { type: "removed"; id: number }
  | { type: "requestFailed"; error: ApiError };

export const initialAccountsState: AccountsState = { status: "loading" };

function busy(state: Ready): boolean {
  return state.adding !== null || state.removingId !== null;
}

export function accountsReducer(
  state: AccountsState,
  event: AccountsEvent,
): AccountsState {
  if (state.status === "loading") {
    if (event.type === "loaded")
      return {
        status: "ready",
        accounts: event.accounts,
        draft: "",
        adding: null,
        removingId: null,
        error: null,
      };
    if (event.type === "loadFailed")
      return { status: "failed", error: event.error };
    return state;
  }
  if (state.status === "failed") {
    return event.type === "reload" ? { status: "loading" } : state;
  }
  switch (event.type) {
    case "draftChanged":
      return { ...state, draft: event.draft, error: null };
    case "addRequested": {
      const handle = state.draft.trim();
      if (busy(state)) return state;
      if (handle === "")
        return {
          ...state,
          error: {
            kind: "validation",
            message: "Enter a handle",
            field: "handle",
          },
        };
      return { ...state, adding: handle, error: null };
    }
    case "added":
      return {
        ...state,
        accounts: [...state.accounts, event.account],
        draft: "",
        adding: null,
      };
    case "removeRequested":
      if (busy(state)) return state;
      return { ...state, removingId: event.id, error: null };
    case "removed":
      return {
        ...state,
        accounts: state.accounts.filter((a) => a.id !== event.id),
        removingId: null,
      };
    case "requestFailed":
      return { ...state, adding: null, removingId: null, error: event.error };
    case "reload":
      return { status: "loading" };
    default:
      return state;
  }
}
