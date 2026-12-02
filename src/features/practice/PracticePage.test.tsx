import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { PracticePage } from "./PracticePage";
import type { PracticeIncoming } from "./usePracticeEvents";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    listFolders: vi.fn(),
    practiceStatus: vi.fn(),
    openInZed: vi.fn(),
  };
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

function folder(id: number, partial: Partial<api.Folder> = {}): api.Folder {
  return {
    id,
    judge: "codeforces",
    externalId: `${id}/A`,
    name: `Problem ${id}`,
    url: `https://codeforces.com/contest/${id}/problem/A`,
    path: `C:\\Solutions\\codeforces\\${id}A`,
    sourceFile: "Main.java",
    timeLimitMs: 1500,
    memoryLimitMb: 256,
    interactive: false,
    inputKind: "stdin",
    outputKind: "stdout",
    runsOffReason: null,
    createdAt: "2026-12-02T10:00:00.000Z",
    ...partial,
  };
}

function status(listener: api.ListenerStatus): api.PracticeStatus {
  return {
    listener,
    solutionsRoot: "C:\\Solutions",
    zed: { found: true, path: "C:\\Zed\\zed.exe" },
  };
}

describe("PracticePage", () => {
  it("lists folders newest first with the listener status and the first selected", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    const list = await screen.findByRole("list", { name: "Solution folders" });
    const buttons = list.querySelectorAll("button");
    expect(buttons[0].textContent).toContain("Problem 2");
    expect(buttons[1].textContent).toContain("Problem 1");
    expect(buttons[0].getAttribute("aria-current")).toBe("true");
    expect(screen.getByRole("status").textContent).toBe(
      "Listening on 127.0.0.1:1327",
    );
    expect(screen.getByText("1500 ms")).toBeTruthy();
  });

  it("selects a folder on click", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: /Problem 1/ }));

    expect(
      screen.getByRole("heading", { name: "Problem 1", level: 2 }),
    ).toBeTruthy();
  });

  it("selects a newly received folder through the incoming event", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    const first: PracticeIncoming = {
      seq: 1,
      kind: "received",
      folder: folder(1),
    };
    const { rerender } = render(<PracticePage incoming={first} />);
    await screen.findByRole("list", { name: "Solution folders" });

    rerender(
      <PracticePage
        incoming={{ seq: 2, kind: "received", folder: folder(5) }}
      />,
    );

    const current = await screen.findByRole("button", { name: /Problem 5/ });
    expect(current.getAttribute("aria-current")).toBe("true");
    expect(
      screen.getByRole("heading", { name: "Problem 5", level: 2 }),
    ).toBeTruthy();
  });

  it("shows a message that names the page, and dismisses it", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    const url = "https://atcoder.jp/contests/abc300/tasks/abc300_a";

    render(
      <PracticePage
        incoming={{ seq: 1, kind: "rejected", message: `Can't use ${url}` }}
      />,
    );

    expect((await screen.findByRole("alert")).textContent).toContain(url);
    fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says when the port is in use", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "portInUse", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    expect((await screen.findByRole("status")).textContent).toContain(
      "Port 1327 in use",
    );
    expect(screen.getByText("No Solution folders yet")).toBeTruthy();
  });

  it("opens the selected folder in Zed", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(2), folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    vi.mocked(api.openInZed).mockResolvedValue(undefined);

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: "Open in Zed" }));

    await waitFor(() => expect(api.openInZed).toHaveBeenCalledWith(2));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows the toolMissing error when Zed is not installed", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([folder(1)]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );
    vi.mocked(api.openInZed).mockRejectedValue({
      kind: "toolMissing",
      message: "Zed was not found. Install Zed, or add its folder to PATH.",
    });

    render(<PracticePage incoming={null} />);
    fireEvent.click(await screen.findByRole("button", { name: "Open in Zed" }));

    expect((await screen.findByRole("alert")).textContent).toContain(
      "Zed was not found",
    );
  });

  it("explains why local runs are off", async () => {
    vi.mocked(api.listFolders).mockResolvedValue([
      folder(1, { runsOffReason: "this problem is interactive" }),
    ]);
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "listening", port: 1327 }),
    );

    render(<PracticePage incoming={null} />);

    expect(
      (await screen.findByText(/Local runs are off/)).textContent,
    ).toContain("this problem is interactive");
  });

  it("shows a load failure with a retry", async () => {
    vi.mocked(api.listFolders).mockRejectedValue({
      kind: "database",
      message: "disk gone",
    });
    vi.mocked(api.practiceStatus).mockResolvedValue(
      status({ state: "stopped" }),
    );

    render(<PracticePage incoming={null} />);

    expect((await screen.findByRole("alert")).textContent).toContain(
      "disk gone",
    );
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
  });
});
