import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../../lib/api";
import { SettingsPage } from "./SettingsPage";

vi.mock("../../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/api")>();
  return {
    ...actual,
    listAccounts: vi.fn(),
    addAccount: vi.fn(),
    removeAccount: vi.fn(),
    health: vi.fn(),
    getSettings: vi.fn(),
    setTrackFailuresSince: vi.fn(),
    setDailyCap: vi.fn(),
    setLevelOverride: vi.fn(),
    getTopicReport: vi.fn(),
    practiceStatus: vi.fn(),
    setSolutionsRoot: vi.fn(),
    setListenerPort: vi.fn(),
  };
});

const defaults: api.Settings = {
  dailyCap: 3,
  struggleThreshold: 2,
  sessionGapSecs: 14400,
  trackFailuresSince: null,
  effectiveTrackFailuresSince: "2026-11-30T00:00:00.000Z",
  solutionsRoot: null,
  listenerPort: 1327,
  levelOverride: null,
};

const listening: api.PracticeStatus = {
  listener: { state: "listening", port: 1327 },
  solutionsRoot: "C:\\Users\\me\\Documents\\Kintsugi Solutions",
  zed: { found: true, path: "C:\\Zed\\zed.exe" },
  jdk: { found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" },
};

const tourist: api.Account = {
  id: 1,
  judge: "codeforces",
  handle: "tourist",
  createdAt: "2026-11-30T00:00:00.000Z",
  lastSuccessAt: null,
  lastError: null,
};

const emptyReport: api.TopicReport = {
  level: 1340,
  levelSource: "inferred",
  inferredLevel: 1340,
  topics: [],
  bands: [],
  comfortCeiling: null,
  practiceNext: [],
  leftOut: { unrated: 0, notInCatalogue: 0, otherJudge: 0 },
  unmappedTags: 0,
  catalogueFetchedAt: null,
};

beforeEach(() => {
  vi.mocked(api.getTopicReport).mockResolvedValue(emptyReport);
  vi.mocked(api.health).mockResolvedValue({ appliedMigrations: 7 });
  vi.mocked(api.getSettings).mockResolvedValue(defaults);
  vi.mocked(api.practiceStatus).mockResolvedValue(listening);
});

afterEach(() => {
  cleanup();
  vi.resetAllMocks();
});

describe("SettingsPage", () => {
  it("lists handles and shows the database health under About", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    const list = await screen.findByRole("list", { name: "Handles" });
    expect(list.textContent).toContain("tourist");
    expect(list.textContent).toContain("Not synced yet");
    expect((await screen.findByRole("status")).textContent).toBe(
      "Database healthy: 7 applied migrations",
    );
  });

  it("adds a handle and asks for a sync", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.addAccount).mockResolvedValue(tourist);
    const onAccountAdded = vi.fn();

    render(<SettingsPage onAccountAdded={onAccountAdded} dataVersion={0} />);
    const input = await screen.findByLabelText("Codeforces handle");
    fireEvent.change(input, { target: { value: " TOURIST " } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await screen.findByRole("list", { name: "Handles" });
    expect(api.addAccount).toHaveBeenCalledWith("TOURIST");
    expect(onAccountAdded).toHaveBeenCalledOnce();
    expect((input as HTMLInputElement).value).toBe("");
  });

  it("shows a bad handle on the input", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.addAccount).mockRejectedValue({
      kind: "validation",
      message: 'Codeforces has no user "zz"',
      field: "handle",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = await screen.findByLabelText("Codeforces handle");
    fireEvent.change(input, { target: { value: "zz" } });
    fireEvent.click(screen.getByRole("button", { name: "Add" }));

    expect(await screen.findByText('Codeforces has no user "zz"')).toBeTruthy();
    expect(input.getAttribute("aria-invalid")).toBe("true");
  });

  it("removes a handle", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.removeAccount).mockResolvedValue();

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    fireEvent.click(
      await screen.findByRole("button", { name: "Remove tourist" }),
    );

    await waitFor(() =>
      expect(screen.queryByRole("list", { name: "Handles" })).toBeNull(),
    );
    expect(api.removeAccount).toHaveBeenCalledWith(1);
  });

  it("shows the effective tracking date and saves a new one", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.setTrackFailuresSince).mockResolvedValue({
      ...defaults,
      trackFailuresSince: "2026-06-15T00:00:00.000Z",
      effectiveTrackFailuresSince: "2026-06-15T00:00:00.000Z",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = (await screen.findByLabelText(
      "Track failures since",
    )) as HTMLInputElement;
    expect(input.value).toBe("2026-11-30");
    expect(
      screen.getByText(/Default: 30 days before you added your first handle/),
    ).toBeTruthy();
    const reset = screen.getByRole("button", { name: "Reset" });
    expect((reset as HTMLButtonElement).disabled).toBe(true);
    expect(
      (
        screen.getByRole("button", {
          name: "Save tracking date",
        }) as HTMLButtonElement
      ).disabled,
    ).toBe(true);

    fireEvent.change(input, { target: { value: "2026-06-15" } });
    fireEvent.click(screen.getByRole("button", { name: "Save tracking date" }));

    await waitFor(() =>
      expect(api.setTrackFailuresSince).toHaveBeenCalledWith("2026-06-15"),
    );
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Reset" }) as HTMLButtonElement)
          .disabled,
      ).toBe(false),
    );
  });

  it("resets the tracking date to the default", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.getSettings).mockResolvedValue({
      ...defaults,
      trackFailuresSince: "2026-06-15T00:00:00.000Z",
      effectiveTrackFailuresSince: "2026-06-15T00:00:00.000Z",
    });
    vi.mocked(api.setTrackFailuresSince).mockResolvedValue(defaults);

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    fireEvent.click(await screen.findByRole("button", { name: "Reset" }));

    await waitFor(() =>
      expect(api.setTrackFailuresSince).toHaveBeenCalledWith(null),
    );
    await waitFor(() =>
      expect(
        (screen.getByLabelText("Track failures since") as HTMLInputElement)
          .value,
      ).toBe("2026-11-30"),
    );
  });

  it("shows a bad tracking date on the field", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.setTrackFailuresSince).mockRejectedValue({
      kind: "validation",
      message: "the date must look like 2026-12-01",
      field: "trackFailuresSince",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = await screen.findByLabelText("Track failures since");
    fireEvent.change(input, { target: { value: "2026-06-15" } });
    fireEvent.click(screen.getByRole("button", { name: "Save tracking date" }));

    expect(
      await screen.findByText("the date must look like 2026-12-01"),
    ).toBeTruthy();
    expect(input.getAttribute("aria-invalid")).toBe("true");
  });

  it("shows the daily cap and saves a new one", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.setDailyCap).mockResolvedValue({ ...defaults, dailyCap: 7 });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = (await screen.findByLabelText(
      "Daily review cap",
    )) as HTMLInputElement;
    expect(input.value).toBe("3");

    fireEvent.change(input, { target: { value: "7" } });
    fireEvent.click(screen.getByRole("button", { name: "Save daily cap" }));

    await waitFor(() => expect(api.setDailyCap).toHaveBeenCalledWith(7));
    await waitFor(() => expect(input.value).toBe("7"));
  });

  it("shows a rejected daily cap on the field", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.setDailyCap).mockRejectedValue({
      kind: "validation",
      message: "the daily cap must be 1 to 20",
      field: "dailyCap",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = await screen.findByLabelText("Daily review cap");
    fireEvent.change(input, { target: { value: "25" } });
    fireEvent.click(screen.getByRole("button", { name: "Save daily cap" }));

    expect(
      await screen.findByText("the daily cap must be 1 to 20"),
    ).toBeTruthy();
    expect(input.getAttribute("aria-invalid")).toBe("true");
    expect((input as HTMLInputElement).value).toBe("25");
  });

  it("shows a non-validation cap save error at page level", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    vi.mocked(api.setDailyCap).mockRejectedValue({
      kind: "database",
      message: "disk is full",
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const input = await screen.findByLabelText("Daily review cap");
    fireEvent.change(input, { target: { value: "5" } });
    fireEvent.click(screen.getByRole("button", { name: "Save daily cap" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toBe("disk is full");
    expect(input.getAttribute("aria-invalid")).not.toBe("true");
  });

  it("reloads handles when a sync finishes", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([tourist]);
    const { rerender } = render(
      <SettingsPage onAccountAdded={() => {}} dataVersion={0} />,
    );
    await screen.findByRole("list", { name: "Handles" });

    vi.mocked(api.listAccounts).mockResolvedValue([
      { ...tourist, lastSuccessAt: new Date().toISOString() },
    ]);
    rerender(<SettingsPage onAccountAdded={() => {}} dataVersion={1} />);

    expect(await screen.findByText("Synced just now")).toBeTruthy();
  });
  it("shows where folders go, the port and that the listener is running", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    const root =
      await screen.findByLabelText<HTMLInputElement>("Solutions folder");
    expect(root.value).toBe("");
    expect(root.placeholder).toBe(listening.solutionsRoot);
    expect(screen.getByLabelText<HTMLInputElement>("Listener port").value).toBe(
      "1327",
    );
    expect(screen.getByText("Listening on 127.0.0.1:1327")).toBeTruthy();
  });

  it("says when the port is in use", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue({
      ...listening,
      listener: { state: "portInUse", port: 1327 },
    });

    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    expect(await screen.findByText(/Port 1327 in use/)).toBeTruthy();
  });

  it("rejects a port outside 1024 to 65535 without calling the backend", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const port = await screen.findByLabelText("Listener port");

    fireEvent.change(port, { target: { value: "80" } });
    fireEvent.click(screen.getByRole("button", { name: "Save listener port" }));

    expect(
      await screen.findByText(/whole number from 1024 to 65535/),
    ).toBeTruthy();
    expect(api.setListenerPort).not.toHaveBeenCalled();
  });

  it("saves the port and shows the restarted listener", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.setListenerPort).mockResolvedValue({
      ...defaults,
      listenerPort: 1400,
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const port = await screen.findByLabelText("Listener port");

    fireEvent.change(port, { target: { value: "1400" } });
    vi.mocked(api.practiceStatus).mockResolvedValue({
      ...listening,
      listener: { state: "listening", port: 1400 },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save listener port" }));

    expect(await screen.findByText("Listening on 127.0.0.1:1400")).toBeTruthy();
    expect(api.setListenerPort).toHaveBeenCalledWith(1400);
  });

  it("shows where Zed was found", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    expect(await screen.findByText("Zed found: C:\\Zed\\zed.exe")).toBeTruthy();
  });

  it("says when Zed is not found", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.practiceStatus).mockResolvedValue({
      ...listening,
      zed: { found: false, path: null },
      jdk: { found: true, version: "25.0.1", path: "/opt/jdk/bin/javac" },
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    expect((await screen.findByText(/Zed not found/)).textContent).toContain(
      "Install Zed",
    );
  });

  it("shows the JDK version, or says when no JDK 21 is found", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    const { unmount } = render(
      <SettingsPage onAccountAdded={() => {}} dataVersion={0} />,
    );
    expect(
      await screen.findByText("JDK 25.0.1 found: /opt/jdk/bin/javac"),
    ).toBeTruthy();
    unmount();

    vi.mocked(api.practiceStatus).mockResolvedValue({
      ...listening,
      zed: { found: true, path: "/opt/zed/zed" },
      jdk: { found: false, version: null, path: null },
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    expect(await screen.findByText(/No JDK 21 or newer found/)).toBeTruthy();
  });

  it("saves a solutions folder and resets it to the default", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.setSolutionsRoot).mockResolvedValueOnce({
      ...defaults,
      solutionsRoot: "D:\\Code",
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const root = await screen.findByLabelText("Solutions folder");

    fireEvent.change(root, { target: { value: "D:\\Code" } });
    fireEvent.click(
      screen.getByRole("button", { name: "Save solutions folder" }),
    );
    await waitFor(() =>
      expect(api.setSolutionsRoot).toHaveBeenCalledWith("D:\\Code"),
    );

    vi.mocked(api.setSolutionsRoot).mockResolvedValueOnce(defaults);
    const reset = await screen.findByRole("button", {
      name: "Reset solutions folder",
    });
    await waitFor(() =>
      expect((reset as HTMLButtonElement).disabled).toBe(false),
    );
    fireEvent.click(reset);
    await waitFor(() =>
      expect(api.setSolutionsRoot).toHaveBeenLastCalledWith(null),
    );
  });

  it("shows the worked-out level as the placeholder of an empty level field", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);

    const field = (await screen.findByLabelText(
      "Your level",
    )) as HTMLInputElement;

    expect(field.value).toBe("");
    expect(field.placeholder).toBe("1340");
  });

  it("refreshes the worked-out level when a sync finishes", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    const { rerender } = render(
      <SettingsPage onAccountAdded={() => {}} dataVersion={0} />,
    );
    const field = (await screen.findByLabelText(
      "Your level",
    )) as HTMLInputElement;

    vi.mocked(api.getTopicReport).mockResolvedValue({
      ...emptyReport,
      inferredLevel: 1410,
    });
    rerender(<SettingsPage onAccountAdded={() => {}} dataVersion={1} />);

    await waitFor(() => expect(field.placeholder).toBe("1410"));
  });

  it("saves a level and clears it with an empty field", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.setLevelOverride).mockResolvedValueOnce({
      ...defaults,
      levelOverride: 1450,
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const field = (await screen.findByLabelText(
      "Your level",
    )) as HTMLInputElement;

    fireEvent.change(field, { target: { value: "1450" } });
    fireEvent.click(screen.getByRole("button", { name: "Save your level" }));
    await waitFor(() =>
      expect(api.setLevelOverride).toHaveBeenCalledWith(1450),
    );
    await waitFor(() => expect(field.value).toBe("1450"));

    vi.mocked(api.setLevelOverride).mockResolvedValueOnce(defaults);
    fireEvent.change(field, { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save your level" }));
    await waitFor(() =>
      expect(api.setLevelOverride).toHaveBeenLastCalledWith(null),
    );
  });

  it("shows an out-of-range level on the field", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    vi.mocked(api.setLevelOverride).mockRejectedValue({
      kind: "validation",
      message: "the level must be between 0 and 4000",
      field: "levelOverride",
    });
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const field = await screen.findByLabelText("Your level");

    fireEvent.change(field, { target: { value: "5000" } });
    fireEvent.click(screen.getByRole("button", { name: "Save your level" }));

    expect(
      await screen.findByText("the level must be between 0 and 4000"),
    ).toBeTruthy();
    expect(field.getAttribute("aria-invalid")).toBe("true");
  });

  it("rejects text that is not a whole number without saving", async () => {
    vi.mocked(api.listAccounts).mockResolvedValue([]);
    render(<SettingsPage onAccountAdded={() => {}} dataVersion={0} />);
    const field = await screen.findByLabelText("Your level");

    fireEvent.change(field, { target: { value: "abc" } });
    fireEvent.click(screen.getByRole("button", { name: "Save your level" }));

    expect(await screen.findByText(/whole number from 0 to 4000/)).toBeTruthy();
    expect(api.setLevelOverride).not.toHaveBeenCalled();
  });
});
