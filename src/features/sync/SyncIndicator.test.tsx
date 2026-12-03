import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { SyncStatus } from "../../lib/api";
import { SyncIndicator } from "./SyncIndicator";
import { initialSyncState, type SyncState } from "./syncMachine";

afterEach(cleanup);

const now = new Date("2026-11-30T12:00:00.000Z");

function withStatus(partial: Partial<SyncStatus>): SyncState {
  return {
    ...initialSyncState,
    status: {
      seq: 1,
      running: false,
      fetched: 0,
      inserted: 0,
      lastFinishedAt: null,
      errors: [],
      warnings: [],
      ...partial,
    },
  };
}

describe("SyncIndicator", () => {
  it("says when it last synced and how much was new", () => {
    render(
      <SyncIndicator
        state={withStatus({
          lastFinishedAt: "2026-11-30T11:55:00.000Z",
          inserted: 12,
        })}
        onSync={() => {}}
        now={now}
      />,
    );
    expect(screen.getByRole("status").textContent).toBe(
      "Synced 5 min ago · 12 new",
    );
  });

  it("says it has never synced", () => {
    render(<SyncIndicator state={withStatus({})} onSync={() => {}} />);
    expect(screen.getByRole("status").textContent).toBe("Not synced yet");
  });

  it("shows progress and disables the button while syncing", () => {
    render(
      <SyncIndicator
        state={withStatus({ running: true, fetched: 500 })}
        onSync={() => {}}
      />,
    );
    expect(screen.getByText("Syncing… 500 fetched")).toBeTruthy();
    const button = screen.getByRole("button", { name: "Sync now" });
    expect((button as HTMLButtonElement).disabled).toBe(true);
  });

  it("lists account errors and start failures", () => {
    const state = {
      ...withStatus({ errors: ["tourist: network error: offline"] }),
      error: { kind: "network" as const, message: "no client" },
    };
    render(<SyncIndicator state={state} onSync={() => {}} />);
    expect(screen.getByRole("alert").textContent).toBe(
      "Sync failed: tourist: network error: offlineSync failed: no client",
    );
  });

  it("shows warnings without marking the sync as failed", () => {
    render(
      <SyncIndicator
        state={withStatus({
          warnings: ["Problem list not refreshed: offline"],
        })}
        onSync={() => {}}
      />,
    );
    expect(
      screen.getByText("Problem list not refreshed: offline"),
    ).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("calls onSync when clicked", () => {
    const onSync = vi.fn();
    render(<SyncIndicator state={withStatus({})} onSync={onSync} />);
    fireEvent.click(screen.getByRole("button", { name: "Sync now" }));
    expect(onSync).toHaveBeenCalledOnce();
  });
});
