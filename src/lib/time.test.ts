import { describe, expect, it } from "vitest";
import { ago, daysFrom, dueLabel } from "./time";

// Local times, so the tests hold in any time zone.
const now = new Date(2026, 10, 30, 10, 0, 0);
const at = (day: number, hour = 10, minute = 0) =>
  new Date(2026, 10, day, hour, minute).toISOString();

describe("daysFrom", () => {
  it("counts calendar days, not 24-hour spans", () => {
    expect(daysFrom(at(30, 23, 59), now)).toBe(0);
    expect(daysFrom(at(30, 0, 0), now)).toBe(0);
    expect(daysFrom(new Date(2026, 11, 1, 0, 1).toISOString(), now)).toBe(1);
    expect(daysFrom(at(29, 23, 59), now)).toBe(-1);
  });
});

describe("dueLabel", () => {
  it("names today, tomorrow, later and overdue", () => {
    expect(dueLabel(at(30, 22), now)).toBe("Due today");
    expect(dueLabel(new Date(2026, 11, 1).toISOString(), now)).toBe(
      "Due tomorrow",
    );
    expect(dueLabel(new Date(2026, 11, 5).toISOString(), now)).toBe(
      "Due in 5 days",
    );
    expect(dueLabel(at(29), now)).toBe("Overdue by 1 day");
    expect(dueLabel(at(20), now)).toBe("Overdue by 10 days");
  });
});

describe("ago", () => {
  it("scales from seconds to days", () => {
    expect(ago(at(30, 9, 59), now)).toBe("1 min ago");
    expect(ago(new Date(now.getTime() - 5_000).toISOString(), now)).toBe(
      "just now",
    );
    expect(ago(at(30, 7), now)).toBe("3 h ago");
    expect(ago(at(29, 8), now)).toBe("yesterday");
    expect(ago(at(26), now)).toBe("4 days ago");
  });
});
