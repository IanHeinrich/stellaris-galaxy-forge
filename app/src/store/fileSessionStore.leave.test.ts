import { beforeEach, describe, expect, it } from "vitest";
import type { Issue } from "../generated/Issue";
import type { SaveReply } from "../generated/SaveReply";
import { detail } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { askedTitles, questions } from "../test/questions";
import { later, until } from "../test/wait";
import { useFileSessionStore } from "./fileSessionStore";
import { OPEN_RESULT, SCENARIO_RESULT, editResult, saveResult } from "./fixture";
import { useQuestionStore } from "./questionStore";
import { applyOp } from "./editor/editorEdits";
import { answers, edit, resetSession, session, withIssues } from "./sessionFixture";

const TITLE = "Save your changes to 2206.11.16.sav?";
const PATH = OPEN_RESULT.path;
const OTHER = "C:/mods/other.txt";
const CLOUD_PATH = "C:/Steam/userdata/1/281990/remote/save games/test/cloud.sav";

const issue = (severity: Issue["severity"], code: Issue["code"]): Issue => ({
  severity,
  code,
  message: detail("something is wrong"),
  systems: [],
  note: false,
});

const question = () => useQuestionStore.getState().asked?.question ?? null;
const asked = () => until(() => expect(question()).not.toBeNull());
const answer = (reply: string | null) => useQuestionStore.getState().answer(reply);

beforeEach(async () => {
  resetSession();
  mockedIpc.openDocument.mockImplementation(async (path) => ({ ...OPEN_RESULT, path }));
  mockedIpc.save.mockResolvedValue(saveResult());
  await session().openSave(PATH);
  await edit();
  withIssues([]);
});

describe("the question on leaving unsaved work", () => {
  it("names the document, and offers to stay, to go without saving, and to save", async () => {
    questions.mockReset();
    const leaving = session().confirmDiscard();
    await asked();
    expect(question()).toEqual({
      title: TITLE,
      text: ["Changes you don't save are lost."],
      answers: [
        { answer: "discard", label: "Don't save" },
        { answer: "save", label: "Save" },
      ],
    });
    answer(null);
    expect(await leaving).toBe(false);
  });

  it("isn't asked with nothing unsaved", async () => {
    await session().save();
    questions.mockClear();
    expect(await session().confirmDiscard()).toBe(true);
    expect(questions).not.toHaveBeenCalled();
  });

  it("waits for a save being written, and isn't asked once that lands", async () => {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(write.promise);
    const saving = session().save();
    await until(() => expect(session().saving).toBe(true));
    const leaving = session().confirmDiscard();
    write.land(saveResult());
    expect(await leaving).toBe(true);
    await saving;
    expect(questions).not.toHaveBeenCalled();
  });

  it("goes with the document it is about, and nothing is left", async () => {
    questions.mockReset();
    const leaving = session().confirmDiscard();
    await asked();
    await session().openSave(OTHER);
    expect(question()).toBeNull();
    expect(await leaving).toBe(false);
  });

  it("goes when the file is read again under it", async () => {
    questions.mockReset();
    const leaving = session().confirmDiscard();
    await asked();
    mockedIpc.reloadDocument.mockResolvedValueOnce(OPEN_RESULT);
    await session().noteDiskChange({ path: PATH, change: "changed", dirty: true });
    await session().answerDiskChange("reload");
    expect(question()).toBeNull();
    expect(await leaving).toBe(false);
  });

  it("stays up when the player tries to leave again", async () => {
    questions.mockReset();
    const leaving = session().confirmDiscard();
    await asked();
    expect(await session().confirmDiscard()).toBe(false);
    expect(question()?.title).toBe(TITLE);
    answer("discard");
    expect(await leaving).toBe(true);
  });
});

/** What stands when the player picks Save, and whether they then leave with their work on disk. */
const SAVES: {
  when: string;
  arm: () => void;
  leaves: boolean;
  /** What is so afterwards of a player who stays. */
  kept?: () => void;
}[] = [
  { when: "it lands", arm: () => undefined, leaves: true },
  {
    when: "the write fails",
    arm: () => mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") }),
    leaves: false,
    kept: () => expect(session().saveError).toBe("The last save failed: disk full"),
  },
  {
    when: "it is stopped at new issues",
    arm: () => {
      withIssues([issue("error", "lane_self")]);
      answers.saveIssues = "cancel";
    },
    leaves: false,
  },
  {
    when: "the player goes to look at the issues",
    arm: () => {
      withIssues([issue("error", "lane_self")]);
      answers.saveIssues = "review";
    },
    leaves: false,
    kept: () => expect(session().pausedSave?.count).toBe(1),
  },
  {
    when: "the new issues are agreed to",
    arm: () => withIssues([issue("error", "lane_self")]),
    leaves: true,
  },
  ...(
    [
      ["the game is running", () => mockedIpc.stellarisPid.mockResolvedValue(4242)],
      ["a check fails", () => mockedIpc.editCrashed.mockRejectedValue(new Error("no"))],
      ["an edit may be incomplete", () => mockedIpc.editCrashed.mockResolvedValue(true)],
      [
        "the file is Steam Cloud's",
        () => useFileSessionStore.setState({ path: CLOUD_PATH, cloud: true }),
      ],
      [
        "links disagree",
        () =>
          mockedIpc.save.mockResolvedValueOnce({
            outcome: "links_disagree",
            findings: [issue("warning", "reference_mismatch")],
          }),
      ],
    ] as const
  ).flatMap(([what, stand]) => [
    {
      when: `${what} and the player cancels`,
      arm: () => {
        stand();
        answers.saveAnyway = false;
      },
      leaves: false,
    },
    { when: `${what} and the player goes on`, arm: () => void stand(), leaves: true },
  ]),
  {
    when: "a broken link is in the way, even with a copy saved",
    arm: () => {
      mockedIpc.save.mockResolvedValueOnce({
        outcome: "links_broken",
        findings: [issue("error", "reference_broken")],
      });
      mockedIpc.saveDialog.mockResolvedValue("C:/saves/copy.sav");
      mockedIpc.saveCopy.mockResolvedValue(saveResult({ path: "C:/saves/copy.sav" }));
    },
    leaves: false,
    kept: () => expect(mockedIpc.saveCopy).toHaveBeenCalledOnce(),
  },
  {
    when: "an edit lands while it is written",
    arm: () => mockedIpc.save.mockResolvedValueOnce(saveResult({ dirty: true })),
    leaves: false,
  },
  {
    when: "another save is still asking its questions",
    arm: () => useFileSessionStore.setState({ checkingSave: true }),
    leaves: false,
  },
];

describe("saving on the way out", () => {
  it.each(SAVES)("when $when", async ({ arm, leaves, kept }) => {
    arm();
    questions.mockReturnValue("save");
    expect(await session().confirmDiscard()).toBe(leaves);
    expect(session().dirty).toBe(!leaves);
    kept?.();
  });

  it.each([
    ["cancel", false],
    ["overwrite", true],
    ["save_as", true],
  ] as const)("when the file changed on disk and the player picks %s", async (reply, leaves) => {
    mockedIpc.save.mockRejectedValueOnce({ kind: "changed_on_disk", message: detail("newer") });
    mockedIpc.saveDialog.mockResolvedValue("C:/saves/other.sav");
    mockedIpc.saveAs.mockResolvedValue(saveResult({ path: "C:/saves/other.sav" }));
    questions.mockReturnValue("save");
    const leaving = session().confirmDiscard();
    await until(() => expect(session().changedOnDiskPrompt).not.toBeNull());
    session().answerChangedOnDisk(reply);
    expect(await leaving).toBe(leaves);
    expect(session().dirty).toBe(!leaves);
  });

  it("says that the save failed, and why, before the player goes on with the file", async () => {
    mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    questions.mockReset();
    const leaving = session().confirmDiscard();
    await asked();
    answer("save");
    await until(() => expect(question()?.cancel).toBeNull());
    expect(question()).toEqual({
      title: "2206.11.16.sav wasn't saved",
      text: ["The last save failed: disk full"],
      cancel: null,
      answers: [{ answer: "ok", label: "OK" }],
    });
    answer(null);
    expect(await leaving).toBe(false);
  });

  it("says nothing of an earlier save that failed when this one was only cancelled", async () => {
    mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    await session().save();
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    answers.saveAnyway = false;
    questions.mockReturnValue("save");
    expect(await session().confirmDiscard()).toBe(false);
    expect(askedTitles()).toEqual([TITLE]);
    expect(session().saveError).toBe("The last save failed: disk full");
  });

  it("isn't left when another document took its place while it was written", async () => {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(write.promise);
    questions.mockReturnValue("save");
    const leaving = session().confirmDiscard();
    await until(() => expect(session().saving).toBe(true));
    await session().openSave(OTHER);
    write.land(saveResult());
    expect(await leaving).toBe(false);
  });
});

describe("a document with no file yet", () => {
  beforeEach(async () => {
    mockedIpc.newScenario.mockResolvedValue({ ...SCENARIO_RESULT, path: null });
    mockedIpc.saveAs.mockResolvedValue(saveResult({ path: "C:/mods/new.txt" }));
    questions.mockReturnValueOnce("discard");
    await session().newScenario("Nine Worlds", 500, 0);
    await edit();
    withIssues([]);
    questions.mockClear();
    questions.mockReturnValue("save");
  });

  it.each([
    ["C:/mods/new.txt", true],
    [null, false],
  ])("asks where it goes: %s", async (picked, leaves) => {
    mockedIpc.saveDialog.mockResolvedValueOnce(picked);
    expect(await session().confirmDiscard()).toBe(leaves);
    expect(questions.mock.calls[0][0].answers.at(-1)?.label).toBe("Save as…");
    expect(session().dirty).toBe(!leaves);
  });
});

/** Every way out of an open document, and what shows it was taken. */
const WAYS: Record<string, { leave: () => Promise<unknown>; left: () => number }> = {
  close: { leave: () => session().close(), left: () => mockedIpc.closeDocument.mock.calls.length },
  reload: {
    leave: () => session().reload(),
    left: () => mockedIpc.openDocument.mock.calls.length - 1,
  },
  "open another file": {
    leave: () => session().openScenario(OTHER),
    left: () => mockedIpc.openDocument.mock.calls.length - 1,
  },
  "a new scenario": {
    leave: () => session().newScenario("Nine Worlds", 500, 0),
    left: () => mockedIpc.newScenario.mock.calls.length,
  },
  "a backup opened as a copy": {
    leave: () =>
      session().openCopy(PATH, { path: `${PATH}.bak` } as Parameters<
        ReturnType<typeof session>["openCopy"]
      >[1]),
    left: () => mockedIpc.openBackupCopy.mock.calls.length,
  },
};

describe.each(Object.keys(WAYS))("%s with unsaved changes", (way) => {
  beforeEach(() => {
    mockedIpc.newScenario.mockResolvedValue({ ...SCENARIO_RESULT, path: null });
    mockedIpc.openBackupCopy.mockResolvedValue({ ...OPEN_RESULT, path: null });
  });

  it.each([
    ["Cancel", null, 0, 0],
    ["Don't save", "discard", 0, 1],
    ["Save", "save", 1, 1],
  ] as const)("%s", async (_button, reply, writes, left) => {
    questions.mockReturnValue(reply);
    await WAYS[way].leave();
    expect(askedTitles()).toEqual([TITLE]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(writes);
    expect(WAYS[way].left()).toBe(left);
    if (left === 0) expect(session()).toMatchObject({ path: PATH, dirty: true, status: "ready" });
  });

  it("stays, with the work, when the save fails", async () => {
    questions.mockReturnValue("save");
    mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    await WAYS[way].leave();
    expect(WAYS[way].left()).toBe(0);
    expect(session()).toMatchObject({
      path: PATH,
      dirty: true,
      status: "ready",
      saveError: "The last save failed: disk full",
    });
  });
});

it("an edit still on its way is asked about once it lands", async () => {
  await session().save();
  questions.mockClear();
  questions.mockReturnValue(null);
  const applied = later<ReturnType<typeof editResult>>();
  mockedIpc.applyOp.mockReturnValueOnce(applied.promise);
  const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
  const leaving = session().confirmDiscard();
  expect(questions).not.toHaveBeenCalled();
  applied.land(editResult());
  await editing;
  expect(await leaving).toBe(false);
  expect(askedTitles()).toEqual([TITLE]);
});
