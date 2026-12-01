import { describe, expect, it } from "vitest";
import { shouldSyncOnLaunch } from "./launchSync";

const NOW = Date.parse("2026-12-01T12:00:00Z");
const ago = (minutes: number) => new Date(NOW - minutes * 60_000).toISOString();

describe("shouldSyncOnLaunch", () => {
  it.each([
    ["no accounts", [], false],
    ["never synced", [{ lastSuccessAt: null }], true],
    ["14 minutes old", [{ lastSuccessAt: ago(14) }], false],
    ["16 minutes old", [{ lastSuccessAt: ago(16) }], true],
    [
      "one fresh, one never synced",
      [{ lastSuccessAt: ago(1) }, { lastSuccessAt: null }],
      true,
    ],
    [
      "newest of two is fresh",
      [{ lastSuccessAt: ago(60) }, { lastSuccessAt: ago(5) }],
      false,
    ],
  ])("%s", (_name, accounts, expected) => {
    expect(shouldSyncOnLaunch(accounts, NOW)).toBe(expected);
  });
});
