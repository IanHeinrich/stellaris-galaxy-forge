import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { onCrashed } from "../api/events";
import { mockedIpc } from "../test/ipc";
import { later, until } from "../test/wait";
import { OPEN_RESULT, saveResult } from "./fixture";
import { useBugReportStore } from "./bugReportStore";
import { answers, asked, edit, resetSession, session, withIssues, wording } from "./sessionFixture";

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
    expect(wording(asked[0]).title).toBe("One of your changes may be incomplete");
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
