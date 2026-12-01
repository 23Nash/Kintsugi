import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { ProblemStatus } from "../../lib/api";
import { StatusBadge } from "./StatusBadge";

afterEach(cleanup);

describe("StatusBadge", () => {
  it("labels every status and uses gold only for repaired", () => {
    const statuses: ProblemStatus[] = [
      "attempted",
      "solved",
      "broken",
      "repaired",
      "mastered",
      "retired",
    ];
    const seen = statuses.map((status) => {
      const { container, unmount } = render(<StatusBadge status={status} />);
      const text = container.textContent;
      const gold =
        container.querySelector(".ui-verdict--repaired, .ui-badge--gold") !==
        null;
      unmount();
      return [text, gold];
    });
    expect(seen).toEqual([
      ["Attempted", false],
      ["Solved", false],
      ["Broken", false],
      ["Repaired", true],
      ["Mastered", false],
      ["Retired", false],
    ]);
  });
});
