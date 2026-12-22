import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { BUG_REPORTS_URL } from "../../generated/shell";
import { useProblemReportStore } from "../../store/problemReportStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { detail } from "../../test/builders";
import { buttonIn, buttons, elements, menuItem, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { CrashNotice } from "../chrome/CrashNotice";
import { HelpMenuItems } from "../chrome/HelpMenu";
import { CrashDialog } from "./CrashDialog";
import { ProblemReportDialog } from "./ProblemReportDialog";

const REPORT = 'Galaxy Forge 0.32.0\n\n  Moved Sol #1 & "Deneb"\n';

const writeText = vi.fn<(text: string) => Promise<void>>();
const dialog = () => renderToStaticMarkup(<ProblemReportDialog />);
const notice = () => shown(renderToStaticMarkup(<CrashNotice />));
const crash = () => shown(renderToStaticMarkup(<CrashDialog />));

/** The text in the dialog's text area. */
const reportShown = () =>
  (
    elements(<ProblemReportDialog />).find((el) => el.type === "textarea")!.props as {
      value: string;
    }
  ).value;

const press = (label: string) => buttonIn(<ProblemReportDialog />, label)!.props.onClick();

beforeEach(() => {
  resetStores();
  armSession();
  mockedIpc.problemReport.mockResolvedValue(REPORT);
  writeText.mockReset().mockResolvedValue();
  vi.stubGlobal("navigator", { clipboard: { writeText } });
});

afterEach(() => vi.unstubAllGlobals());

describe("the problem report", () => {
  it("opens from the Help menu, and Copy copies exactly what it shows", async () => {
    expect(dialog()).toBe("");
    menuItem(<HelpMenuItems dismiss={() => undefined} />, "Report a problem").props.onClick();
    expect(buttonIn(<ProblemReportDialog />, "Copy")!.props.disabled).toBe(true);
    await until(() => expect(reportShown()).toBe(REPORT));
    expect(shown(dialog())).toContain("Galaxy Forge sends nothing by itself.");
    expect(buttons(dialog())).toEqual([
      "Use GitHub instead",
      "Copy and open Steam",
      "Copy",
      "Open log folder",
      "Close",
    ]);

    press("Copy");
    await until(() => expect(buttons(dialog())[2]).toBe("Copied"));
    expect(writeText.mock.calls).toEqual([[reportShown()]]);
    press("Close");
    expect(dialog()).toBe("");
  });

  it("opens the log folder, and shows why it failed", async () => {
    mockedIpc.openLogFolder.mockRejectedValue({ kind: "internal", message: detail("no folder") });
    await useProblemReportStore.getState().openReport();
    press("Open log folder");
    await until(() => expect(shown(dialog())).toContain("no folder"));
  });

  it("copies the report before it opens Steam or GitHub to paste it in", async () => {
    const opened: string[] = [];
    writeText.mockImplementation(async (text) => void opened.push(text));
    mockedIpc.openUrl.mockImplementation(async (url) => void opened.push(url));
    mockedIpc.openNewIssue.mockImplementation(async () => void opened.push("new issue"));
    await useProblemReportStore.getState().openReport();
    press("Copy and open Steam");
    await until(() => expect(opened).toEqual([REPORT, BUG_REPORTS_URL]));
    press("Use GitHub instead");
    await until(() => expect(opened.slice(2)).toEqual([REPORT, "new issue"]));
  });

  it("still leads to the logs when the report can't be written", async () => {
    mockedIpc.problemReport.mockRejectedValue({ kind: "internal", message: detail("no log") });
    await useProblemReportStore.getState().openReport();
    expect(shown(dialog())).toContain("no log");
    expect(buttonIn(<ProblemReportDialog />, "Copy")!.props.disabled).toBe(true);
    expect(buttonIn(<ProblemReportDialog />, "Open log folder")!.props.disabled).toBeUndefined();
    press("Copy and open Steam");
    await until(() => expect(mockedIpc.openUrl).toHaveBeenCalledWith(BUG_REPORTS_URL));
    expect(writeText).not.toHaveBeenCalled();
  });
});

describe("the notice after a crash", () => {
  it("shows once with no document open, until it is dismissed", async () => {
    mockedIpc.crashedLastTime.mockResolvedValueOnce(true).mockResolvedValue(false);
    expect(notice()).toBe("");
    await useProblemReportStore.getState().start();
    expect(notice()).toBe("Galaxy Forge crashed last time. Report a problem Dismiss");
    buttonIn(<CrashNotice />, "Dismiss")!.props.onClick();
    expect(notice()).toBe("");
    await useProblemReportStore.getState().start();
    expect(notice()).toBe("");
  });

  it("opens the report and goes away", async () => {
    mockedIpc.crashedLastTime.mockResolvedValue(true);
    await useProblemReportStore.getState().start();
    buttonIn(<CrashNotice />, "Report a problem")!.props.onClick();
    await until(() => expect(reportShown()).toBe(REPORT));
    expect(notice()).toBe("");
  });
});

describe("the dialog when something crashed and the app goes on", () => {
  it("says so, and warns only of a change that may be incomplete", () => {
    expect(crash()).toBe("");
    useProblemReportStore.setState({ crash: { editIncomplete: false } });
    expect(crash()).toBe("Galaxy Forge hit a problem You can keep working. Report a problem Close");
    useProblemReportStore.setState({ crash: { editIncomplete: true } });
    expect(crash()).toContain("Your last change may be incomplete.");
    buttonIn(<CrashDialog />, "Close")!.props.onClick();
    expect(crash()).toBe("");
  });
});
