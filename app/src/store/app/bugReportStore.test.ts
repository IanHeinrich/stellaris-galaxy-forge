import { beforeEach, describe, expect, it, vi } from "vitest";

import { onBugReportPhase, onCrashed, onLink } from "../../api/events";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { later, until } from "../../test/wait";
import { OPEN_RESULT, saveResult } from "../fixture";
import { useBugReportStore } from "./bugReportStore";
import {
  answers,
  asked,
  edit,
  resetSession,
  session,
  withIssues,
  wording,
} from "../sessionFixture";
import { useUpdateStore } from "./updateStore";
import {} from "../../test/questions";

const report = () => useBugReportStore.getState();

beforeEach(resetSession);

describe("a crash the app lives on from", () => {
  /** Starts the store and returns what the shell calls when it crashes. */
  async function started(): Promise<() => void> {
    let crashed: () => void = () => undefined;
    vi.mocked(onCrashed).mockImplementation(async (handler) => {
      crashed = handler;
      return () => undefined;
    });
    mockedIpc.crashedLastTime.mockResolvedValue(false);
    await report().start();
    return crashed;
  }

  it("is told, and asks nothing of the shell with no document open", async () => {
    const crash = await started();
    crash();
    expect(report().crash).toEqual({ editIncomplete: false });
    expect(mockedIpc.editCrashed).not.toHaveBeenCalled();
    report().closeCrash();
    expect(report().crash).toBeNull();
  });

  it("says when the last change to the open document may be incomplete", async () => {
    const crash = await started();
    await session().openSave(OPEN_RESULT.path);
    mockedIpc.editCrashed.mockResolvedValue(true);
    crash();
    await until(() => expect(report().crash).toEqual({ editIncomplete: true }));
  });

  it("stays closed when it is closed before the shell answers", async () => {
    const crash = await started();
    await session().openSave(OPEN_RESULT.path);
    const { promise, land } = later<boolean>();
    mockedIpc.editCrashed.mockReturnValue(promise);
    crash();
    report().closeCrash();
    land(true);
    await promise;
    expect(report().crash).toBeNull();
  });
});

describe("a link to the form", () => {
  /** Starts the store, with or without a link that started the app, and returns what opens one. */
  async function started(byLink: boolean): Promise<() => Promise<void>> {
    let told: () => void = () => undefined;
    vi.mocked(onCrashed).mockResolvedValue(() => undefined);
    vi.mocked(onLink).mockImplementation(async (handler) => {
      told = handler;
      return () => undefined;
    });
    mockedIpc.crashedLastTime.mockResolvedValue(false);
    mockedIpc.bugReport.mockResolvedValue("- Galaxy Forge\n");
    mockedIpc.bugReportFiles.mockResolvedValue([]);
    mockedIpc.takeLink.mockResolvedValue(byLink);
    await report().start();
    return async () => {
      mockedIpc.takeLink.mockResolvedValueOnce(true);
      told();
      await flush();
    };
  }

  it("opens it at the start, once, and leaves an ordinary start alone", async () => {
    await started(true);
    expect(report()).toMatchObject({ open: true, report: "- Galaxy Forge\n" });
    report().closeReport();
    await started(false);
    expect(report().open).toBe(false);
  });

  it("opens it while the app runs, and only when the shell says the link asks for it", async () => {
    const open = await started(false);
    mockedIpc.takeLink.mockResolvedValueOnce(false);
    vi.mocked(onLink).mock.calls[0][0]();
    await flush();
    expect(report().open).toBe(false);
    await open();
    expect(report().open).toBe(true);
  });

  it("changes nothing in a form that is open, a report on its way or one that is sent", async () => {
    const open = await started(false);
    await report().openReport();
    report().fill({ what: "It broke" });
    for (const stage of [
      { at: "form", stopped: "cancelled" },
      { at: "sending", phase: { phase: "connecting" }, cancelling: false },
      { at: "sent", number: "GF-1", missing: [] },
    ] as const) {
      useBugReportStore.setState({ stage });
      const before = report();
      await open();
      expect(report()).toBe(before);
    }
    expect(mockedIpc.bugReport).toHaveBeenCalledTimes(1);
  });

  it("keeps what the player typed before closing the form", async () => {
    const open = await started(false);
    report().fill({ what: "It broke" });
    await open();
    expect(report()).toMatchObject({ open: true, form: { what: "It broke" } });
  });

  it("leaves a crash the player has yet to read under the form", async () => {
    const open = await started(false);
    useBugReportStore.setState({ crash: { editIncomplete: true } });
    await open();
    expect(report()).toMatchObject({ open: true, crash: { editIncomplete: true } });
  });

  it("answers the notice after a crash, as the button on it does", async () => {
    const open = await started(false);
    useBugReportStore.setState({ crashedLastTime: true });
    await open();
    expect(report()).toMatchObject({ open: true, crashedLastTime: false });
  });

  it("leaves a question the player has yet to answer under the form", async () => {
    const open = await started(false);
    await session().openSave(OPEN_RESULT.path);
    await edit();
    withIssues([]);
    answers.saveAnyway = null;
    mockedIpc.editCrashed.mockResolvedValue(true);
    mockedIpc.save.mockResolvedValue(saveResult());
    const saving = session().save();
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
    await open();
    expect(report().open).toBe(true);
    session().answerSaveAnyway(true);
    await saving;
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("waits for a save that is loading, so the report has it", async () => {
    const open = await started(false);
    const { promise, land } = later<typeof OPEN_RESULT>();
    mockedIpc.openDocument.mockReturnValueOnce(promise);
    const opening = session().openSave(OPEN_RESULT.path);
    await until(() => expect(mockedIpc.openDocument).toHaveBeenCalled());
    await open();
    expect(report().open).toBe(false);
    land(OPEN_RESULT);
    await opening;
    await until(() => expect(report().open).toBe(true));
  });

  it("waits for an update that is installing, which would end the app under it", async () => {
    const open = await started(false);
    useUpdateStore.setState({ status: "installing" });
    await open();
    expect(report().open).toBe(false);
    useUpdateStore.setState({ status: "failed" });
    await until(() => expect(report().open).toBe(true));
  });
});

describe("the report", () => {
  it("is asked for in the language shown, and drops one that lands after it closed", async () => {
    const { promise, land } = later<string>();
    mockedIpc.bugReport.mockReturnValueOnce(promise);
    mockedIpc.bugReportFiles.mockResolvedValue([{ kind: "log", name: "a.log", size: 1 }]);
    const opening = report().openReport();
    expect(mockedIpc.bugReport).toHaveBeenCalledWith("en");
    report().closeReport();
    land("old");
    await opening;
    expect(report()).toMatchObject({ open: false, report: null, files: null });
  });
});

describe("the open file", () => {
  const LOG = { kind: "log", name: "a.log", size: 1 } as const;
  const SAVE = { kind: "document", name: "a.sav", size: 1 } as const;

  beforeEach(() => {
    mockedIpc.bugReport.mockResolvedValue("- Galaxy Forge\n");
    mockedIpc.bugReportFiles.mockResolvedValue([LOG]);
  });

  it("is missed when the shell couldn't read it, until it can", async () => {
    await session().openSave(OPEN_RESULT.path);
    await report().openReport();
    expect(report().openFileUnread).toBe(true);
    report().closeReport();
    mockedIpc.bugReportFiles.mockResolvedValue([LOG, SAVE]);
    await report().openReport();
    expect(report().openFileUnread).toBe(false);
  });

  it("is not missed when nothing is open", async () => {
    await report().openReport();
    expect(report().openFileUnread).toBe(false);
  });
});

describe("a report cancelled before the shell has it", () => {
  it("is never handed over", async () => {
    mockedIpc.bugReport.mockResolvedValue("- Galaxy Forge\n");
    mockedIpc.bugReportFiles.mockResolvedValue([]);
    mockedIpc.cancelBugReport.mockResolvedValue();
    mockedIpc.sendBugReport.mockResolvedValue({ outcome: "sent", number: "GF-1", missing: [] });
    const { promise, land } = later<() => void>();
    vi.mocked(onBugReportPhase).mockReturnValueOnce(promise);
    await report().openReport();
    report().fill({ what: "It broke", place: "app" });
    const sending = report().send();
    await report().cancelSend();
    const stop = vi.fn<() => void>();
    land(stop);
    await sending;
    expect(mockedIpc.sendBugReport).not.toHaveBeenCalled();
    expect(report().stage).toEqual({ at: "form", stopped: "cancelled" });
    expect(report().form.what).toBe("It broke");
    expect(stop).toHaveBeenCalledTimes(1);
  });
});

describe("saving a document a crash may have left half changed", () => {
  const COPY = "C:/saves/copy.sav";

  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    withIssues([]);
    mockedIpc.save.mockResolvedValue(saveResult());
    mockedIpc.saveAs.mockResolvedValue(saveResult());
    mockedIpc.editCrashed.mockResolvedValue(true);
  });

  it("asks with Cancel in focus, and writes nothing on Cancel", async () => {
    answers.saveAnyway = false;
    await session().save();
    expect(asked).toHaveLength(1);
    expect(asked[0].focus).toBe("cancel");
    expect(wording(asked[0]).title).toBe("Save over this file?");
    expect(mockedIpc.save).not.toHaveBeenCalled();
  });

  it("writes when told to, and asks again the next time", async () => {
    await session().save();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    await session().save();
    expect(asked).toHaveLength(2);
  });

  it("doesn't ask when Save As picks a new file", async () => {
    mockedIpc.saveDialog.mockResolvedValue(COPY);
    await session().saveAs();
    expect(asked).toEqual([]);
    expect(mockedIpc.saveAs).toHaveBeenCalledTimes(1);
  });

  it("asks when Save As picks the document's own file", async () => {
    answers.saveAnyway = false;
    mockedIpc.saveDialog.mockResolvedValue(session().path!);
    await session().saveAs();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
  });

  it("doesn't ask when nothing crashed", async () => {
    mockedIpc.editCrashed.mockResolvedValue(false);
    await session().save();
    expect(asked).toEqual([]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });
});
