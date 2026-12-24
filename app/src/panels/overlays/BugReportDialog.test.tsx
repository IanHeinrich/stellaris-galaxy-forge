import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { onBugReportPhase } from "../../api/events";
import type { BugReportFailure } from "../../generated/BugReportFailure";
import type { BugReportFile } from "../../generated/BugReportFile";
import type { BugReportOutcome } from "../../generated/BugReportOutcome";
import type { BugReportPhase } from "../../generated/BugReportPhase";
import { BUG_REPORTS_URL } from "../../generated/shell";
import { useBugReportStore } from "../../store/bugReportStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { OPEN_RESULT } from "../../store/fixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { detail } from "../../test/builders";
import { buttonIn, buttons, elements, menuItem, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { later, until } from "../../test/wait";
import { CrashNotice } from "../chrome/CrashNotice";
import { HelpMenuItems } from "../chrome/HelpMenu";
import { CrashDialog } from "./CrashDialog";
import { BugReportDialog } from "./BugReportDialog";

const REPORT = 'Galaxy Forge 0.32.0\n\n  Moved Sol #1 & "Deneb"\n';

const writeText = vi.fn<(text: string) => Promise<void>>();
const dialog = () => renderToStaticMarkup(<BugReportDialog />);
const notice = () => shown(renderToStaticMarkup(<CrashNotice />));
const crash = () => shown(renderToStaticMarkup(<CrashDialog />));

type Input = ReactElement<{
  value: string;
  type?: string;
  checked?: boolean;
  className?: string;
  onChange(e: { target: { value: string; checked: boolean } }): void;
}>;

const inputs = (is: (input: Input) => boolean) =>
  elements(<BugReportDialog />).filter(
    (el): el is Input => (el.type === "textarea" || el.type === "input") && is(el as Input),
  );

/** The report in the dialog. */
const reportShown = () => inputs((el) => el.props.className === "report-text")[0].props.value;

const press = (label: string) => buttonIn(<BugReportDialog />, label)!.props.onClick();
const canPress = (label: string) => buttonIn(<BugReportDialog />, label)!.props.disabled !== true;
const state = () => useBugReportStore.getState();

const FILES: BugReportFile[] = [
  { kind: "log", name: "today.log", size: 2048 },
  { kind: "previous-log", name: "before.log", size: 1024 },
  { kind: "game-log", name: "error.log", size: 512 },
  { kind: "document", name: "2210.01.01.sav", size: 3 * 1024 * 1024 },
  { kind: "backup", name: "2210.01.01.sav.bak-1", size: 3 * 1024 * 1024 },
];

const typeWhat = (value: string) =>
  inputs((el) => el.type === "textarea")[0].props.onChange({ target: { value, checked: false } });

/** Fills in what is asked for, for a bug seen in `place`. */
function fillIn(place: "In Galaxy Forge" | "In Stellaris afterwards"): void {
  typeWhat("The map went blank");
  const radio = inputs((el) => el.props.type === "radio")[place === "In Galaxy Forge" ? 0 : 1];
  radio.props.onChange({ target: { value: "", checked: true } });
}

const ticks = () => inputs((el) => el.props.type === "checkbox");

/** The label of the button that takes the focus as the dialog's stage is drawn, if one does. */
const focused = () =>
  elements(<BugReportDialog />)
    .filter((el) => el.type === "button" && (el.props as { autoFocus?: boolean }).autoFocus)
    .map((el) => shown(renderToStaticMarkup(el)));

beforeEach(() => {
  resetStores();
  armSession();
  mockedIpc.bugReport.mockResolvedValue(REPORT);
  mockedIpc.bugReportFiles.mockResolvedValue(FILES);
  mockedIpc.cancelBugReport.mockResolvedValue();
  vi.mocked(onBugReportPhase).mockResolvedValue(() => undefined);
  writeText.mockReset().mockResolvedValue();
  vi.stubGlobal("navigator", { clipboard: { writeText } });
});

afterEach(() => vi.unstubAllGlobals());

describe("the bug report form", () => {
  it("opens from the Help menu, and says that nothing is sent yet", async () => {
    expect(dialog()).toBe("");
    menuItem(<HelpMenuItems dismiss={() => undefined} />, "Report a bug").props.onClick();
    expect(canPress("Copy")).toBe(false);
    expect(canPress("Send")).toBe(false);
    await until(() => expect(reportShown()).toBe(REPORT));
    expect(canPress("Send")).toBe(true);
    expect(shown(dialog())).toContain("Nothing is sent until you press Send.");
    expect(buttons(dialog())).toEqual([
      "Close",
      "Send",
      "Copy",
      "Copy and open Steam",
      "Copy and open GitHub",
      "Open log folder",
    ]);
    expect(inputs((el) => el.props.checked === true && el.props.type === "radio")).toEqual([]);
  });

  it("has nothing that Enter in a field could send it by", async () => {
    await state().openReport();
    expect(elements(<BugReportDialog />).map((el) => el.type)).not.toContain("form");
    expect(dialog()).not.toContain('type="submit"');
  });

  it("points out what is missing once Send is pressed, and sends nothing", async () => {
    await state().openReport();
    expect(shown(dialog())).not.toContain("Say what went wrong.");
    press("Send");
    expect(shown(dialog())).toContain("Say what went wrong.");
    expect(shown(dialog())).toContain("Pick where it went wrong.");
    typeWhat("The map went blank");
    expect(shown(dialog())).not.toContain("Say what went wrong.");
    press("Send");
    expect(shown(dialog())).toContain("Pick where it went wrong.");
    typeWhat("  ");
    expect(shown(dialog())).toContain("Say what went wrong.");
    expect(mockedIpc.sendBugReport).not.toHaveBeenCalled();
  });

  it("offers each file ticked, and Stellaris's log only for a bug in Stellaris", async () => {
    await state().openReport();
    fillIn("In Galaxy Forge");
    expect(ticks().map((tick) => tick.props.checked)).toEqual([true, true, true, true]);
    expect(shown(dialog())).toContain("The open file, as last saved 2210.01.01.sav · 3.0 MB");
    expect(shown(dialog())).not.toContain("error.log");
    fillIn("In Stellaris afterwards");
    expect(ticks()).toHaveLength(5);
    expect(shown(dialog())).toContain("Stellaris's error log error.log");
  });

  it("says when the open file couldn't be read", async () => {
    const unread = "Galaxy Forge can't read the open file right now, so it won't be sent.";
    await useFileSessionStore.getState().openSave(OPEN_RESULT.path);
    await state().openReport();
    expect(shown(dialog())).not.toContain(unread);
    for (const files of [FILES.slice(0, 2), []]) {
      mockedIpc.bugReportFiles.mockResolvedValue(files);
      await state().openReport();
      expect(shown(dialog())).toContain(unread);
    }
  });

  it("sends what is typed, ticked and shown, and forgets it once it is sent", async () => {
    const outcome: BugReportOutcome = {
      outcome: "sent",
      number: "GF-ACDEFG",
      missing: [{ kind: "backup", reason: "too_large" }],
    };
    mockedIpc.sendBugReport.mockResolvedValue(outcome);
    await state().openReport();
    fillIn("In Stellaris afterwards");
    ticks()[1].props.onChange({ target: { value: "", checked: false } });
    press("Send");
    expect(shown(dialog())).toContain("Connecting…");
    await until(() => expect(state().stage.at).toBe("sent"));
    expect(mockedIpc.sendBugReport.mock.calls[0][0]).toEqual({
      what: "The map went blank",
      before: "",
      place: "game",
      contact: "",
      report: REPORT,
      language: "en",
      files: ["log", "game-log", "document", "backup"],
    });
    expect(shown(dialog())).toContain("Report number: GF-ACDEFG");
    expect(shown(dialog())).toContain("2210.01.01.sav.bak-1 is too large to send now.");
    expect(dialog()).toContain('role="status"');
    expect(focused()).toEqual(["Close"]);
    press("Copy");
    await until(() => expect(writeText).toHaveBeenCalledWith("GF-ACDEFG"));

    press("Close");
    await state().openReport();
    expect(state()).toMatchObject({ stage: { at: "form" }, form: { what: "", left: [] } });
  });

  it("shows how far it has got, and stays open until it ends or is cancelled", async () => {
    let tell: (phase: BugReportPhase) => void = () => undefined;
    vi.mocked(onBugReportPhase).mockImplementation(async (handler) => {
      tell = handler;
      return () => undefined;
    });
    const { promise, land } = later<BugReportOutcome>();
    mockedIpc.sendBugReport.mockReturnValue(promise);
    await state().openReport();
    fillIn("In Galaxy Forge");
    press("Send");
    await until(() => expect(mockedIpc.sendBugReport).toHaveBeenCalled());
    expect(focused()).toEqual(["Cancel"]);
    tell({ phase: "waiting_for_check" });
    expect(shown(dialog())).toContain("Finish the check that opened in your browser.");
    tell({ phase: "sending", sent: 1024 * 1024, total: 4 * 1024 * 1024 });
    expect(shown(dialog())).toContain("Sending, 1.0 MB of 4.0 MB");
    expect(dialog()).toContain("width:25%");
    expect(buttons(dialog())).toEqual(["Cancel"]);

    press("Cancel");
    expect(buttons(dialog())).toEqual(["Cancelling…"]);
    press("Cancelling…");
    expect(mockedIpc.cancelBugReport).toHaveBeenCalledTimes(1);
    land({ outcome: "cancelled" });
    await until(() => expect(shown(dialog())).toContain("You cancelled the report."));
    expect(focused()).toEqual(["Close"]);
    expect(state().form.what).toBe("The map went blank");
  });

  it.each<[BugReportFailure, string]>([
    [{ reason: "no_connection" }, "can't reach the report server"],
    [{ reason: "closed" }, "The report server is closed at the moment."],
    [{ reason: "too_many_reports", retry_after: 1750 }, "Try again in 30 minutes."],
    [{ reason: "too_many_reports", retry_after: 20 }, "Try again in 1 minute."],
    [{ reason: "unavailable", retry_after: 5400 }, "Try again in 2 hours."],
    [{ reason: "unavailable", retry_after: null }, "Try again later."],
    [{ reason: "check_not_finished" }, "wasn't finished in time"],
    [{ reason: "server_error" }, "Something went wrong on the report server."],
  ])("says why a report wasn't sent and keeps what is typed: %o", async (failure, said) => {
    mockedIpc.sendBugReport.mockResolvedValue({ outcome: "not_sent", failure });
    await state().openReport();
    fillIn("In Galaxy Forge");
    press("Send");
    await until(() => expect(shown(dialog())).toContain(said));
    expect(shown(dialog())).toContain("What you typed is still here.");
    press("Close");
    await state().openReport();
    expect(state()).toMatchObject({
      stage: { at: "form", stopped: null },
      form: { what: "The map went blank", place: "app" },
    });
  });

  it("goes without files when the shell can't look for them", async () => {
    mockedIpc.bugReportFiles.mockRejectedValue(new Error("no folder"));
    mockedIpc.sendBugReport.mockResolvedValue({ outcome: "cancelled" });
    await state().openReport();
    fillIn("In Galaxy Forge");
    press("Send");
    await until(() => expect(mockedIpc.sendBugReport).toHaveBeenCalled());
    expect(mockedIpc.sendBugReport.mock.calls[0][0].files).toEqual([]);
  });
});

describe("closing the window", () => {
  it("asks first while a report is being sent, and only then", async () => {
    expect(await state().confirmLeave()).toBe(true);
    expect(mockedIpc.confirm).not.toHaveBeenCalled();
    const { promise, land } = later<BugReportOutcome>();
    mockedIpc.sendBugReport.mockReturnValue(promise);
    await state().openReport();
    fillIn("In Galaxy Forge");
    press("Send");
    mockedIpc.confirm.mockResolvedValueOnce(false);
    expect(await state().confirmLeave()).toBe(false);
    expect(mockedIpc.confirm.mock.calls[0][0]).toBe(
      "Your bug report is still being sent. Stop and close Galaxy Forge?",
    );
    land({ outcome: "cancelled" });
    await until(() => expect(state().stage.at).toBe("form"));
    expect(await state().confirmLeave()).toBe(true);
  });
});

describe("posting the report without sending it", () => {
  it("copies what is typed with the report, but not the contact detail", async () => {
    await state().openReport();
    press("Copy");
    await until(() => expect(writeText).toHaveBeenLastCalledWith(REPORT));
    expect(buttons(dialog())).toContain("Copied");

    state().fill({ before: "I moved Sol", contact: "ann@example.com" });
    fillIn("In Galaxy Forge");
    expect(buttons(dialog())).toContain("Copy");
    press("Copy");
    await until(() => expect(writeText).toHaveBeenCalledTimes(2));
    expect(writeText.mock.lastCall![0]).toBe(
      "What went wrong?\nThe map went blank\n\n" +
        "What did you do just before?\nI moved Sol\n\n" +
        `Where did it go wrong?\nIn Galaxy Forge\n\n${REPORT}`,
    );
  });

  it("opens the log folder, and shows why it failed", async () => {
    mockedIpc.openLogFolder.mockRejectedValue({ kind: "internal", message: detail("no folder") });
    await state().openReport();
    press("Open log folder");
    await until(() => expect(shown(dialog())).toContain("no folder"));
  });

  it("copies the report before it opens Steam or GitHub to paste it in", async () => {
    const opened: string[] = [];
    writeText.mockImplementation(async (text) => void opened.push(text));
    mockedIpc.openUrl.mockImplementation(async (url) => void opened.push(url));
    mockedIpc.openNewIssue.mockImplementation(async () => void opened.push("new issue"));
    await state().openReport();
    press("Copy and open Steam");
    await until(() => expect(opened).toEqual([REPORT, BUG_REPORTS_URL]));
    press("Copy and open GitHub");
    await until(() => expect(opened.slice(2)).toEqual([REPORT, "new issue"]));
  });

  it("still leads to the logs when the report can't be written", async () => {
    mockedIpc.bugReport.mockRejectedValue({ kind: "internal", message: detail("no log") });
    await state().openReport();
    expect(shown(dialog())).toContain("no log");
    expect(canPress("Copy")).toBe(false);
    expect(canPress("Open log folder")).toBe(true);
    press("Copy and open Steam");
    await until(() => expect(mockedIpc.openUrl).toHaveBeenCalledWith(BUG_REPORTS_URL));
    expect(writeText).not.toHaveBeenCalled();
  });
});

describe("the notice after a crash", () => {
  it("shows once with no document open, until it is dismissed", async () => {
    mockedIpc.crashedLastTime.mockResolvedValueOnce(true).mockResolvedValue(false);
    expect(notice()).toBe("");
    await useBugReportStore.getState().start();
    expect(notice()).toBe("Galaxy Forge crashed last time. Report a bug Dismiss");
    buttonIn(<CrashNotice />, "Dismiss")!.props.onClick();
    expect(notice()).toBe("");
    await useBugReportStore.getState().start();
    expect(notice()).toBe("");
  });

  it("opens the report and goes away", async () => {
    mockedIpc.crashedLastTime.mockResolvedValue(true);
    await useBugReportStore.getState().start();
    buttonIn(<CrashNotice />, "Report a bug")!.props.onClick();
    await until(() => expect(reportShown()).toBe(REPORT));
    expect(notice()).toBe("");
  });
});

describe("the dialog when something crashed and the app goes on", () => {
  it("says so, and warns only of a change that may be incomplete", () => {
    expect(crash()).toBe("");
    useBugReportStore.setState({ crash: { editIncomplete: false } });
    expect(crash()).toBe("Galaxy Forge hit a problem You can keep working. Report a bug Close");
    useBugReportStore.setState({ crash: { editIncomplete: true } });
    expect(crash()).toContain("Your last change may be incomplete.");
    buttonIn(<CrashDialog />, "Close")!.props.onClick();
    expect(crash()).toBe("");
  });
});
