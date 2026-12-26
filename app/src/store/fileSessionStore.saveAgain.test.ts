import { beforeEach, describe, expect, it } from "vitest";
import type { Issue } from "../generated/Issue";
import type { SaveReply } from "../generated/SaveReply";
import { detail } from "../test/builders";
import { flush } from "../test/flush";
import { mockedIpc } from "../test/ipc";
import { later, until } from "../test/wait";
import { applyOp } from "./editor/editorEdits";
import { OPEN_RESULT, editResult, saveResult } from "./fixture";
import { answers, asked, edit, resetSession, session, withIssues, wording } from "./sessionFixture";

const CHOSEN = "C:/saves/chosen.sav";
const PID = 4242;

const finding = (code: Issue["code"], text: string): Issue => ({
  severity: "warning",
  code,
  message: detail(text),
  systems: [],
  note: false,
});
const ISSUE = finding("lane_self", "a lane goes nowhere");
const TWICE = finding("reference_mismatch", "starbase 35 is listed twice");
const THRICE = finding("reference_mismatch", "starbase 36 is listed thrice");
const disagree = (...findings: Issue[]): SaveReply => ({ outcome: "links_disagree", findings });
const CHANGED = { kind: "changed_on_disk", message: detail("newer") };

/** An edit that lands with `issues` standing. */
async function lands(...issues: Issue[]): Promise<void> {
  mockedIpc.applyOp.mockResolvedValueOnce(editResult({ issues }));
  await applyOp({ type: "MoveSystem", system: 0, x: 9, y: 9 });
}

/** Lands an edit, with `issues` standing, as the shell looks for the game: after every question. */
function landsAtTheEnd(...issues: Issue[]): void {
  mockedIpc.stellarisPid.mockImplementationOnce(async () => {
    await lands(...issues);
    return PID;
  });
}

const titles = () => asked.map((prompt) => wording(prompt).title);

beforeEach(async () => {
  resetSession();
  await session().openSave(OPEN_RESULT.path);
  await edit();
  withIssues([]);
  mockedIpc.applyOp.mockClear();
  mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
  mockedIpc.saveAs.mockResolvedValue(saveResult({ path: CHOSEN, dirty: false }));
  mockedIpc.saveDialog.mockResolvedValue(CHOSEN);
  mockedIpc.stellarisPid.mockResolvedValue(null);
});

describe.each([
  { how: "Save", save: () => session().save(), writes: () => mockedIpc.save },
  { how: "Save As", save: () => session().saveAs(), writes: () => mockedIpc.saveAs },
])("$how, with an edit landing once its questions are done", ({ save, writes }) => {
  it("asks about the issues it adds, and writes nothing on Cancel", async () => {
    answers.saveIssues = null;
    landsAtTheEnd(ISSUE);
    const saving = save();
    await until(() => expect(session().saveIssuesPrompt).toMatchObject({ count: 1 }));
    expect(writes()).not.toHaveBeenCalled();
    session().answerSaveIssues("cancel");
    await saving;
    expect(writes()).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ dirty: true, checkingSave: false, saving: false });
  });

  it("writes it once they are agreed to", async () => {
    landsAtTheEnd(ISSUE);
    await save();
    expect(writes()).toHaveBeenCalledOnce();
    expect(session().dirty).toBe(false);
  });

  it("asks again when it waits in line in front of the write", async () => {
    answers.saveIssues = null;
    let landing: Promise<void> | null = null;
    mockedIpc.onProgress.mockImplementationOnce(async () => {
      landing = lands(ISSUE);
      return () => undefined;
    });
    const saving = save();
    await until(() => expect(session().saveIssuesPrompt).not.toBeNull());
    expect(writes()).not.toHaveBeenCalled();
    session().answerSaveIssues("save");
    await Promise.all([saving, landing]);
    expect(writes()).toHaveBeenCalledOnce();
  });

  it("asks nothing twice", async () => {
    mockedIpc.editCrashed.mockResolvedValue(true);
    mockedIpc.isCloudSave.mockResolvedValue(true);
    session().setNotice(null);
    landsAtTheEnd();
    mockedIpc.stellarisPid.mockResolvedValue(PID);
    await save();
    expect(writes()).toHaveBeenCalledOnce();
    expect(new Set(titles()).size).toBe(titles().length);
    expect(titles().length).toBeGreaterThan(0);
  });

  it("asks nothing twice about checks that failed", async () => {
    mockedIpc.editCrashed.mockRejectedValue(new Error("no"));
    mockedIpc.turnedOffEdits.mockRejectedValue(new Error("no"));
    let first = true;
    mockedIpc.stellarisPid.mockImplementation(async () => {
      if (first) await lands();
      first = false;
      throw new Error("no");
    });
    await save();
    expect(writes()).toHaveBeenCalledOnce();
    const questions = asked.map((prompt) => wording(prompt).question);
    expect(new Set(questions).size).toBe(questions.length);
    expect(questions.length).toBeGreaterThan(1);
  });
});

it("keeps the file picked for Save As", async () => {
  landsAtTheEnd(ISSUE);
  await session().saveAs();
  expect(mockedIpc.saveDialog).toHaveBeenCalledOnce();
  expect(mockedIpc.saveAs).toHaveBeenCalledExactlyOnceWith(CHOSEN);
});

describe("an edit landing after a refused write", () => {
  /** Saves, with the first write refused by `refusal` once an edit adding ISSUE was asked for. */
  async function refusedOver(refusal: SaveReply | typeof CHANGED) {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(
      write.promise.then((reply) => {
        if ("outcome" in reply) return reply;
        throw reply;
      }),
    );
    const saving = session().save();
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());
    const landing = lands(ISSUE);
    await flush();
    write.land(refusal as SaveReply);
    await landing;
    return saving;
  }

  it.each([
    ["changed on disk", CHANGED],
    ["links that disagree", disagree(TWICE)],
  ])("is asked about before anything is written: %s", async (_, refusal) => {
    answers.saveIssues = "cancel";
    await refusedOver(refusal);
    expect(mockedIpc.save).toHaveBeenCalledOnce();
    expect(session()).toMatchObject({ dirty: true, changedOnDiskPrompt: null });
    expect(asked).toEqual([]);
  });
});

describe("what was agreed to", () => {
  it("still covers a file changed on disk", async () => {
    mockedIpc.save.mockRejectedValueOnce(CHANGED);
    const saving = session().save();
    await until(() => expect(session().changedOnDiskPrompt).not.toBeNull());
    landsAtTheEnd();
    session().answerChangedOnDisk("overwrite");
    await saving;
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
    expect(mockedIpc.save).toHaveBeenLastCalledWith(true);
    expect(session().changedOnDiskPrompt).toBeNull();
  });

  it.each([
    ["the same links that disagree", [TWICE], 1],
    ["links a later edit left disagreeing", [TWICE, THRICE], 2],
  ])("asks about %s", async (_, later, times) => {
    mockedIpc.save.mockResolvedValueOnce(disagree(TWICE)).mockResolvedValueOnce(disagree(...later));
    let looks = 0;
    mockedIpc.stellarisPid.mockImplementation(async () => {
      if (++looks === 2) await lands();
      return null;
    });
    await session().save();
    expect(titles()).toEqual(Array(times).fill("Save with links that disagree?"));
    expect(mockedIpc.save.mock.calls).toEqual([[], [], [false, true]]);
  });

  it("asks for no second file for a copy", async () => {
    const LOST = finding("reference_broken", "fleet 362 has no ship left");
    LOST.severity = "error";
    const broken: SaveReply = { outcome: "links_broken", findings: [LOST] };
    mockedIpc.save.mockResolvedValue(broken);
    mockedIpc.isCloudSave.mockImplementationOnce(async () => {
      await lands();
      return false;
    });
    mockedIpc.isCloudSave.mockResolvedValue(false);
    mockedIpc.saveCopy.mockResolvedValue(saveResult({ path: CHOSEN, dirty: true }));
    await session().save();
    expect(titles()).toEqual(["Save the edited version as a copy?"]);
    expect(mockedIpc.saveDialog).toHaveBeenCalledOnce();
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
    expect(mockedIpc.saveCopy).toHaveBeenCalledExactlyOnceWith(CHOSEN);
  });
});
