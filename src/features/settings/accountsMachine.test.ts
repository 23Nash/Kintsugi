import { describe, expect, it } from "vitest";
import type { Account } from "../../lib/api";
import {
  accountsReducer,
  initialAccountsState,
  type AccountsState,
} from "./accountsMachine";

function account(id: number, handle: string): Account {
  return {
    id,
    judge: "codeforces",
    handle,
    createdAt: "2026-11-30T00:00:00.000Z",
    lastSuccessAt: null,
    lastError: null,
  };
}

const ready = accountsReducer(initialAccountsState, {
  type: "loaded",
  accounts: [account(1, "tourist")],
});

function expectReady(state: AccountsState) {
  if (state.status !== "ready") throw new Error(`not ready: ${state.status}`);
  return state;
}

describe("accountsReducer", () => {
  it("loads, or fails and can reload", () => {
    expect(expectReady(ready).accounts).toHaveLength(1);
    const failed = accountsReducer(initialAccountsState, {
      type: "loadFailed",
      error: { kind: "database", message: "x" },
    });
    expect(failed.status).toBe("failed");
    expect(accountsReducer(failed, { type: "reload" }).status).toBe("loading");
  });

  it("adds the trimmed draft and clears it once added", () => {
    let state = accountsReducer(ready, {
      type: "draftChanged",
      draft: "  Petr ",
    });
    state = accountsReducer(state, { type: "addRequested" });
    expect(expectReady(state).adding).toBe("Petr");
    state = accountsReducer(state, {
      type: "added",
      account: account(2, "Petr"),
    });
    const done = expectReady(state);
    expect(done.accounts.map((a) => a.handle)).toEqual(["tourist", "Petr"]);
    expect(done.draft).toBe("");
    expect(done.adding).toBeNull();
  });

  it("asks for a handle instead of adding an empty one", () => {
    const state = expectReady(accountsReducer(ready, { type: "addRequested" }));
    expect(state.adding).toBeNull();
    expect(state.error?.field).toBe("handle");
  });

  it("keeps the draft and shows the error when adding fails", () => {
    let state = accountsReducer(ready, { type: "draftChanged", draft: "zz" });
    state = accountsReducer(state, { type: "addRequested" });
    state = accountsReducer(state, {
      type: "requestFailed",
      error: { kind: "validation", message: "no user", field: "handle" },
    });
    const failed = expectReady(state);
    expect(failed.draft).toBe("zz");
    expect(failed.error?.message).toBe("no user");
    const typing = expectReady(
      accountsReducer(failed, { type: "draftChanged", draft: "zzz" }),
    );
    expect(typing.error).toBeNull();
  });

  it("removes one request at a time", () => {
    const removing = accountsReducer(ready, { type: "removeRequested", id: 1 });
    expect(expectReady(removing).removingId).toBe(1);
    expect(accountsReducer(removing, { type: "removeRequested", id: 2 })).toBe(
      removing,
    );
    const removed = expectReady(
      accountsReducer(removing, { type: "removed", id: 1 }),
    );
    expect(removed.accounts).toEqual([]);
    expect(removed.removingId).toBeNull();
  });
});
