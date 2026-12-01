// The review ladder's length lives in Rust (`LADDER_DAYS` in
// crates/core/src/review/schedule.rs). The frontend mirrors it as
// `LADDER_STEPS` for "Review 2 of 4". This test keeps the two in step,
// wherever in src/ the constant lives. Globbing reads source text only.
import { describe, expect, it } from "vitest";

const rust = import.meta.glob("/crates/core/src/review/schedule.rs", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

const sources = import.meta.glob(["/src/**/*.{ts,tsx}", "!**/*.test.*"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

function rustLadderLength(text: string): number | undefined {
  const match = /LADDER_DAYS:\s*\[i64;\s*(\d+)\]/.exec(text);
  return match ? Number(match[1]) : undefined;
}

function frontendLadderSteps(
  files: Record<string, string>,
): Record<string, number> {
  const found: Record<string, number> = {};
  for (const [path, text] of Object.entries(files)) {
    const match = /\bLADDER_STEPS\s*=\s*(\d+)/.exec(text);
    if (match) found[path] = Number(match[1]);
  }
  return found;
}

describe("review ladder length", () => {
  it("reads LADDER_DAYS from the Rust schedule", () => {
    const text = Object.values(rust)[0] ?? "";
    expect(rustLadderLength(text)).toBeGreaterThan(0);
  });

  it("matches every LADDER_STEPS in src/ to the Rust ladder", () => {
    const length = rustLadderLength(Object.values(rust)[0] ?? "");
    const found = frontendLadderSteps(sources);
    expect(Object.keys(found).length).toBeGreaterThan(0);
    for (const [path, steps] of Object.entries(found)) {
      expect({ path, steps }).toEqual({ path, steps: length });
    }
  });

  it("parses both declarations", () => {
    expect(rustLadderLength("pub const LADDER_DAYS: [i64; 5] = [1];")).toBe(5);
    expect(
      frontendLadderSteps({ "a.ts": "export const LADDER_STEPS = 3;" }),
    ).toEqual({ "a.ts": 3 });
  });
});
