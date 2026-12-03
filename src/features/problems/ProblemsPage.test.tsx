import { useReducer } from "react";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { ProblemsPage } from "./ProblemsPage";
import { initialProblemsFilter, problemsFilterReducer } from "./problemsFilter";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return { ...actual, listProblems: vi.fn() };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function problem(partial: Partial<api.ProblemSummary>): api.ProblemSummary {
  return {
    id: 1,
    judge: "codeforces",
    externalId: "1950/C",
    name: "Clock Conversion",
    url: null,
    rating: 800,
    status: "solved",
    everRepaired: false,
    submissions: 1,
    lastSubmittedAt: null,
    dueAt: null,
    reviewStep: null,
    topics: [],
    ...partial,
  };
}

function Harness({ dataVersion }: { dataVersion: number }) {
  const [filter, dispatch] = useReducer(
    problemsFilterReducer,
    initialProblemsFilter,
  );
  return (
    <ProblemsPage
      dataVersion={dataVersion}
      filter={filter}
      onFilterChange={dispatch}
      onOpenProblem={() => {}}
    />
  );
}

describe("ProblemsPage filtering", () => {
  const sample = [
    problem({ id: 1, name: "Alpha", externalId: "1/A", status: "broken" }),
    problem({ id: 2, name: "Beta", externalId: "2/B", status: "solved" }),
    problem({ id: 3, name: "Gamma", externalId: "3/C", status: "broken" }),
  ];

  it("filters by status and keeps the header summary over all problems", async () => {
    vi.mocked(api.listProblems).mockResolvedValue(sample);
    render(<Harness dataVersion={0} />);
    await screen.findByRole("table", { name: "Problems" });

    fireEvent.change(screen.getByLabelText("Status"), {
      target: { value: "solved" },
    });

    const rows = within(screen.getByRole("table")).getAllByRole("row");
    expect(rows).toHaveLength(2);
    expect(rows[1].textContent).toContain("Beta");
    expect(screen.getByText("3 problems · 2 broken · 0 repaired")).toBeTruthy();
  });

  it("shows topics and filters by topic together with status", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([
      problem({ id: 1, name: "Alpha", status: "broken", topics: ["dp"] }),
      problem({ id: 2, name: "Beta", status: "solved", topics: ["dp"] }),
      problem({ id: 3, name: "Gamma", status: "broken", topics: ["graphs"] }),
    ]);
    render(<Harness dataVersion={0} />);
    const table = await screen.findByRole("table", { name: "Problems" });
    expect(within(table).getByText("graphs")).toBeTruthy();

    fireEvent.change(screen.getByLabelText("Topic"), {
      target: { value: "dp" },
    });
    expect(within(table).getAllByRole("row")).toHaveLength(3);
    fireEvent.change(screen.getByLabelText("Status"), {
      target: { value: "broken" },
    });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(2);
    expect(rows[1].textContent).toContain("Alpha");
  });

  it("searches name or id case-insensitively", async () => {
    vi.mocked(api.listProblems).mockResolvedValue(sample);
    render(<Harness dataVersion={0} />);
    await screen.findByRole("table", { name: "Problems" });

    fireEvent.change(screen.getByLabelText("Search"), {
      target: { value: "3/c" },
    });
    expect(within(screen.getByRole("table")).getAllByRole("row")).toHaveLength(
      2,
    );
    fireEvent.change(screen.getByLabelText("Search"), {
      target: { value: "ALPHA" },
    });
    expect(
      within(screen.getByRole("table")).getAllByRole("row")[1].textContent,
    ).toContain("Alpha");
  });

  it("renders at most 200 rows and says how many more match", async () => {
    vi.mocked(api.listProblems).mockResolvedValue(
      Array.from({ length: 205 }, (_, i) =>
        problem({ id: i + 1, name: `P${i}`, externalId: `${i}/A` }),
      ),
    );
    render(<Harness dataVersion={0} />);
    const table = await screen.findByRole("table", { name: "Problems" });

    expect(within(table).getAllByRole("row")).toHaveLength(201);
    expect(screen.getByText("5 more match")).toBeTruthy();
    expect(screen.getByText(/^205 problems/)).toBeTruthy();
  });

  it("names the filter when nothing matches", async () => {
    vi.mocked(api.listProblems).mockResolvedValue(sample);
    render(<Harness dataVersion={0} />);
    await screen.findByRole("table", { name: "Problems" });

    fireEvent.change(screen.getByLabelText("Status"), {
      target: { value: "mastered" },
    });

    expect(screen.getByText("No matching problems")).toBeTruthy();
    expect(screen.getByText("Nothing matches status Mastered.")).toBeTruthy();
    expect(screen.getByLabelText("Status")).toBeTruthy();
  });
});

describe("ProblemsPage", () => {
  it("lists problems with their status and a summary", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([
      problem({ id: 1, status: "broken", dueAt: "2020-01-01T00:00:00.000Z" }),
      problem({
        id: 2,
        externalId: "1950/D",
        name: "Product of Binary Decimals",
        status: "repaired",
        everRepaired: true,
      }),
    ]);

    render(<Harness dataVersion={0} />);

    const table = await screen.findByRole("table", { name: "Problems" });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(3);
    expect(rows[1].textContent).toContain("Clock Conversion1950/C");
    expect(rows[1].textContent).toContain("Broken");
    expect(rows[1].textContent).toMatch(/Overdue by \d+ days/);
    expect(rows[2].textContent).toContain("Repaired");
    expect(screen.getByText("2 problems · 1 broken · 1 repaired")).toBeTruthy();
  });

  it("points to Settings when there are no problems", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([]);
    render(<Harness dataVersion={0} />);
    expect(await screen.findByText("No problems yet")).toBeTruthy();
  });

  it("shows a load error", async () => {
    vi.mocked(api.listProblems).mockRejectedValue({
      kind: "database",
      message: "locked",
    });
    render(<Harness dataVersion={0} />);
    expect((await screen.findByRole("alert")).textContent).toBe(
      "Could not load problems: locked",
    );
  });

  it("reloads when the data version changes", async () => {
    vi.mocked(api.listProblems).mockResolvedValue([]);
    const { rerender } = render(<Harness dataVersion={0} />);
    await screen.findByText("No problems yet");
    vi.mocked(api.listProblems).mockResolvedValue([problem({})]);

    rerender(<Harness dataVersion={1} />);

    expect(await screen.findByRole("table", { name: "Problems" })).toBeTruthy();
    expect(api.listProblems).toHaveBeenCalledTimes(2);
  });
});
