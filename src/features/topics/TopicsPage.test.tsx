import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { TopicsPage } from "./TopicsPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, getTopicReport: vi.fn(), openProblemPage: vi.fn() };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function topic(partial: Partial<api.TopicRow>): api.TopicRow {
  return {
    topic: "dp",
    level: 1400,
    se: 120,
    n: 4,
    nEff: 3.5,
    gap: 100,
    weak: false,
    enoughData: true,
    ...partial,
  };
}

function report(partial: Partial<api.TopicReport>): api.TopicReport {
  return {
    level: 1500,
    levelSource: "inferred",
    inferredLevel: 1500,
    topics: [],
    bands: [],
    comfortCeiling: null,
    practiceNext: [],
    leftOut: { unrated: 0, notInCatalogue: 0, otherJudge: 0 },
    unmappedTags: 0,
    catalogueFetchedAt: "2026-12-01T10:00:00.000Z",
    ...partial,
  };
}

describe("TopicsPage", () => {
  it("says whether the level is worked out or set by you", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValueOnce(
      report({ level: 1500, levelSource: "inferred", topics: [topic({})] }),
    );
    const first = render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);
    expect(
      (await screen.findByText(/^Your level:/)).textContent?.replace(
        /\s+/g,
        " ",
      ),
    ).toBe("Your level: 1500 (worked out from your first attempts)");
    first.unmount();

    vi.mocked(api.getTopicReport).mockResolvedValueOnce(
      report({
        level: 1800,
        levelSource: "override",
        inferredLevel: 1500,
        topics: [topic({})],
      }),
    );
    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);
    expect(
      (await screen.findByText(/^Your level:/)).textContent?.replace(
        /\s+/g,
        " ",
      ),
    ).toBe("Your level: 1800 (set by you)");
  });

  it("lists topics with level, uncertainty, count and markers", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({
        topics: [
          topic({ topic: "dp", weak: true }),
          topic({ topic: "math", level: 1600, gap: -100 }),
          topic({ topic: "flows", n: 1, enoughData: false }),
        ],
        leftOut: { unrated: 2, notInCatalogue: 1, otherJudge: 3 },
        unmappedTags: 4,
      }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(
      await screen.findByLabelText(
        "dp: level 1400, plus or minus 120, 4 problems, weak topic",
      ),
    ).toBeTruthy();
    expect(screen.getByText("Your level: 1500", { exact: false })).toBeTruthy();
    expect(screen.getByText("Weak")).toBeTruthy();
    expect(screen.getByText("Not enough data")).toBeTruthy();
    expect(
      screen.getByLabelText(
        "flows: level 1400, plus or minus 120, 1 problem, not enough data",
      ),
    ).toBeTruthy();
    const footnote = screen.getByText(/Left out:/);
    expect(footnote.textContent).toBe(
      "Left out: 2 unrated, 1 not in the catalogue, 3 from other judges. 4 unmapped tags.",
    );
  });

  it("shows a bar per topic comparing its level with the overall level", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({
        level: 1500,
        topics: [
          topic({ topic: "dp", level: 1300 }),
          topic({ topic: "flows", level: 1100, n: 1, enoughData: false }),
        ],
      }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    const dp = await screen.findByRole("meter", {
      name: "dp level 1300, your overall level 1500",
    });
    expect(dp.getAttribute("aria-valuenow")).toBe("1300");
    expect(dp.className).toBe("ui-meter");
    const flows = screen.getByRole("meter", {
      name: "flows level 1100, your overall level 1500",
    });
    expect(flows.className).toBe("ui-meter ui-meter--muted");
  });

  it("makes each topic row reachable with Tab", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({ topics: [topic({ topic: "dp" }), topic({ topic: "math" })] }),
    );
    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    const rows = [
      await screen.findByLabelText(/^dp:/),
      screen.getByLabelText(/^math:/),
    ];
    for (const row of rows) expect(row.tabIndex).toBe(0);
    rows[0].focus();
    expect(document.activeElement).toBe(rows[0]);
  });

  it("says to sync first when the catalogue was never fetched", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({ catalogueFetchedAt: null }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(await screen.findByText("Sync first")).toBeTruthy();
  });

  it("shows an empty state when there are no rated attempts", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(report({ topics: [] }));

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(await screen.findByText("No rated attempts yet")).toBeTruthy();
  });

  it("shows the left-out footnote in the empty state", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({ leftOut: { unrated: 2, notInCatalogue: 1, otherJudge: 0 } }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(await screen.findByText(/2 unrated/)).toBeTruthy();
  });

  it("shows the error", async () => {
    vi.mocked(api.getTopicReport).mockRejectedValue({
      kind: "database",
      message: "disk gone",
    });

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect((await screen.findByRole("alert")).textContent).toContain(
      "disk gone",
    );
  });

  it("refetches when a sync finishes", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({ topics: [topic({})] }),
    );
    const { rerender } = render(
      <TopicsPage dataVersion={0} onOpenTopic={() => {}} />,
    );
    await screen.findByLabelText(/^dp:/);
    expect(api.getTopicReport).toHaveBeenCalledTimes(1);

    rerender(<TopicsPage dataVersion={1} onOpenTopic={() => {}} />);

    await waitFor(() => expect(api.getTopicReport).toHaveBeenCalledTimes(2));
  });

  it("shows the bands table and the comfort ceiling", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({
        topics: [topic({})],
        bands: [
          {
            low: 800,
            high: 999,
            n: 5,
            clean: 5,
            cleanRate: 1,
            lowerBound: 0.5655,
          },
          {
            low: 1000,
            high: 1199,
            n: 4,
            clean: 1,
            cleanRate: 0.25,
            lowerBound: 0.05,
          },
        ],
        comfortCeiling: 800,
      }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(await screen.findByText("Comfort ceiling: 800–999")).toBeTruthy();
    const table = screen.getByRole("table", {
      name: "Results per rating band",
    });
    expect(table.textContent).toContain("1000–1199");
    expect(table.textContent).toContain("100%");
    expect(table.textContent).toContain("57%");
    expect(table.textContent).toContain("25%");
  });

  it("says there is no ceiling yet when no band qualifies", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValue(
      report({
        topics: [topic({})],
        bands: [
          {
            low: 1000,
            high: 1199,
            n: 1,
            clean: 1,
            cleanRate: 1,
            lowerBound: 0.21,
          },
        ],
        comfortCeiling: null,
        practiceNext: [],
      }),
    );

    render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

    expect(await screen.findByText(/No ceiling yet/)).toBeTruthy();
    expect(screen.queryByText(/Comfort ceiling:/)).toBeNull();
  });

  describe("practice next", () => {
    const watermelon: api.Suggestion = {
      judge: "codeforces",
      externalId: "4/A",
      name: "Watermelon",
      rating: 1300,
      solvedCount: 1000,
      url: "https://codeforces.com/problemset/problem/4/A",
      started: false,
    };

    it("lists problems per weak topic, marks started, and starts one", async () => {
      vi.mocked(api.getTopicReport).mockResolvedValue(
        report({
          topics: [topic({ weak: true })],
          practiceNext: [
            {
              topic: "dp",
              problems: [
                watermelon,
                {
                  ...watermelon,
                  externalId: "5/B",
                  name: "Cake",
                  started: true,
                },
              ],
            },
          ],
        }),
      );
      vi.mocked(api.openProblemPage).mockResolvedValue(undefined);
      render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

      const start = await screen.findByRole("button", {
        name: "Start Watermelon",
      });
      expect(screen.getByRole("heading", { name: "dp" })).toBeTruthy();
      expect(screen.getAllByText("Started")).toHaveLength(1);
      expect(start.tabIndex).toBe(0);
      expect(screen.getByRole("button", { name: "Start Cake" }).tabIndex).toBe(
        0,
      );

      fireEvent.click(start);

      await waitFor(() =>
        expect(api.openProblemPage).toHaveBeenCalledWith("codeforces", "4/A"),
      );
    });

    it("shows a message when the catalogue has no match", async () => {
      vi.mocked(api.getTopicReport).mockResolvedValue(
        report({
          topics: [topic({ weak: true })],
          practiceNext: [{ topic: "dp", problems: [] }],
        }),
      );
      render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

      expect(
        await screen.findByText(/No unsolved problems in the catalogue/),
      ).toBeTruthy();
    });

    it("shows the error when the page cannot be opened", async () => {
      vi.mocked(api.getTopicReport).mockResolvedValue(
        report({
          topics: [topic({ weak: true })],
          practiceNext: [{ topic: "dp", problems: [watermelon] }],
        }),
      );
      vi.mocked(api.openProblemPage).mockRejectedValue({
        kind: "internal",
        message: "no browser",
      });
      render(<TopicsPage dataVersion={0} onOpenTopic={() => {}} />);

      fireEvent.click(
        await screen.findByRole("button", { name: "Start Watermelon" }),
      );

      expect(await screen.findByText(/no browser/)).toBeTruthy();
    });
  });

  it("opens the topic on click and on Enter", async () => {
    vi.mocked(api.getTopicReport).mockResolvedValueOnce(
      report({ topics: [topic({ topic: "dp" }), topic({ topic: "graphs" })] }),
    );
    const onOpenTopic = vi.fn();
    render(<TopicsPage dataVersion={0} onOpenTopic={onOpenTopic} />);
    const rows = await screen.findAllByRole("listitem");
    const dp = rows.find((r) => r.textContent?.startsWith("dp"));
    const graphs = rows.find((r) => r.textContent?.startsWith("graphs"));
    fireEvent.click(dp!);
    expect(onOpenTopic).toHaveBeenLastCalledWith("dp");
    fireEvent.keyDown(graphs!, { key: "Enter" });
    expect(onOpenTopic).toHaveBeenLastCalledWith("graphs");
    expect(onOpenTopic).toHaveBeenCalledTimes(2);
  });
});
