import { beforeEach, describe, expect, it } from "vitest";
import type { SaveReply } from "../generated/SaveReply";
import { type ChangedOnDiskAnswer } from "./fileSessionStore";
import { OPEN_RESULT, SCENARIO_RESULT, saveResult } from "./fixture";
import {
  answers,
  asked,
  edit,
  listen,
  resetSession,
  session,
  withIssues,
  wording,
} from "./sessionFixture";
import { useRecentsStore } from "./file/recentsStore";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { detail } from "../test/builders";
import { goOn, questions } from "../test/questions";

beforeEach(resetSession);

describe("save", () => {
  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
  });

  it("save after an edit clears dirty, sets lastSave and path, and notes the clock time", async () => {
    await edit();
    expect(session().dirty).toBe(true);
    expect(session().savedAt).toBeNull();

    const before = Date.now();
    const result = saveResult({ dirty: false });
    mockedIpc.save.mockResolvedValueOnce(result);
    await session().save();

    const state = session();
    expect(state.dirty).toBe(false);
    expect(state.lastSave).toEqual(result);
    expect(state.path).toBe(result.path);
    expect(state.savedAt).toBeGreaterThanOrEqual(before);
    expect(state.error).toBeNull();
  });

  it("save failure leaves dirty true and says so until a save works", async () => {
    await edit();
    mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    await session().save();
    expect(session().dirty).toBe(true);
    expect(session().saveError).toBe("The last save failed: disk full");

    await edit();
    expect(session().saveError).toBe("The last save failed: disk full");

    mockedIpc.save.mockResolvedValueOnce(saveResult());
    await session().save();
    expect(session().saveError).toBeNull();
  });

  it("save reports progress while writing and clears it after", async () => {
    await edit();

    listen.progress = null;
    let finish!: (r: SaveReply) => void;
    mockedIpc.save.mockReturnValueOnce(new Promise<SaveReply>((r) => (finish = r)));
    const p = session().save();
    await until(() => expect(listen.progress).not.toBeNull());
    expect(session().saving).toBe(true);
    listen.progress!({ phase: "write", fraction: 0.43 });
    expect(session().progress).toEqual({ phase: "write", fraction: 0.43 });

    finish(saveResult());
    await p;
    const state = session();
    expect(state.saving).toBe(false);
    expect(state.progress).toBeNull();
    expect(state.dirty).toBe(false);
    expect(listen.unlisten).toHaveBeenCalledTimes(2);
  });

  it("lists the file in Recent once it is saved under another name", async () => {
    const recents = () => useRecentsStore.getState().recents.map((r) => r.path);
    mockedIpc.save.mockResolvedValueOnce(saveResult());
    await session().save();
    expect(recents()).toEqual([OPEN_RESULT.path]);

    const to = "C:/saves/test/renamed.sav";
    mockedIpc.saveDialog.mockResolvedValue(to);
    mockedIpc.saveAs.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    await session().saveAs();
    expect(recents()).toEqual([OPEN_RESULT.path]);

    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: to }));
    await session().saveAs();
    expect(recents()).toEqual([to, OPEN_RESULT.path]);
  });

  it("saveAs cancelled calls no ipc", async () => {
    mockedIpc.saveDialog.mockResolvedValueOnce(null);
    await session().saveAs();
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
  });

  it("saveAs picked calls ipc.saveAs with the path and updates path", async () => {
    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    const result = saveResult({ path: "C:/saves/other.sav" });
    mockedIpc.saveAs.mockResolvedValueOnce(result);

    await session().saveAs();

    expect(mockedIpc.saveAs).toHaveBeenCalledWith("C:/saves/other.sav");
    expect(session().path).toBe("C:/saves/other.sav");
    expect(session().lastSave).toEqual(result);
  });

  it("a refused saveAs keeps the session dirty on its own path and reports the message", async () => {
    await edit();
    mockedIpc.saveDialog.mockResolvedValueOnce("D:/read-only/other.sav");
    mockedIpc.saveAs.mockRejectedValueOnce({ kind: "io", message: detail("access denied") });

    await session().saveAs();

    const state = session();
    expect(state.saveError).toBe("The last save failed: access denied");
    expect(state.dirty).toBe(true);
    expect(state.saving).toBe(false);
    expect(state.path).toBe(OPEN_RESULT.path);
    expect(state.lastSave).toBeNull();
  });

  it("saveAs does nothing without a ready session", async () => {
    await session().close();
    await session().saveAs();
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
  });
});

describe("Steam Cloud", () => {
  const CLOUD_PATH = "C:/Steam/userdata/1/281990/remote/save games/test/cloud.sav";

  async function openCloudSave() {
    mockedIpc.openDocument.mockResolvedValueOnce({ ...OPEN_RESULT, path: CLOUD_PATH, cloud: true });
    await session().openSave(CLOUD_PATH);
    await edit();
    withIssues([]);
  }

  it("open sets cloud from the result and close resets it", async () => {
    await openCloudSave();
    expect(session().cloud).toBe(true);
    questions.mockImplementationOnce(goOn);
    await session().close();
    expect(session().cloud).toBe(false);
  });

  it("save warns once; cancel keeps the session dirty and writes nothing", async () => {
    await openCloudSave();
    answers.saveAnyway = false;
    await session().save();

    expect(asked.map(wording)).toEqual([
      {
        title: "Save into Steam's cloud folder?",
        question: expect.stringContaining("Steam can overwrite this file with the cloud copy."),
        ok: "Save anyway",
      },
    ]);
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().error).toBeNull();
  });

  it("save after agreeing writes, and a second save does not ask again", async () => {
    await openCloudSave();
    mockedIpc.save.mockResolvedValue(saveResult({ path: CLOUD_PATH, cloud: true }));
    await session().save();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().dirty).toBe(false);
    expect(session().cloud).toBe(true);

    await edit();
    withIssues([]);
    await session().save();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
  });

  it("saveAs asks the Rust side about the picked path and warns only for a cloud one", async () => {
    await session().openSave(OPEN_RESULT.path);
    withIssues([]);
    expect(session().cloud).toBe(false);

    mockedIpc.saveDialog.mockResolvedValueOnce(CLOUD_PATH);
    mockedIpc.isCloudSave.mockResolvedValueOnce(true);
    answers.saveAnyway = false;
    await session().saveAs();
    expect(mockedIpc.isCloudSave).toHaveBeenCalledWith(CLOUD_PATH);
    expect(asked).toHaveLength(1);
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();

    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    mockedIpc.isCloudSave.mockResolvedValueOnce(false);
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: "C:/saves/other.sav" }));
    await session().saveAs();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.saveAs).toHaveBeenCalledWith("C:/saves/other.sav");
    expect(session().cloud).toBe(false);
  });

  it("saveAs asks when the check on the picked path fails", async () => {
    await session().openSave(OPEN_RESULT.path);
    withIssues([]);
    mockedIpc.saveDialog.mockResolvedValue(CLOUD_PATH);
    mockedIpc.isCloudSave.mockRejectedValue(new Error("no access"));
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: CLOUD_PATH }));
    answers.saveAnyway = false;
    await session().saveAs();
    expect(asked.map(wording)).toEqual([
      {
        title: "Save without this check?",
        question:
          "Galaxy Forge couldn't check whether this file is in Steam's cloud folder. Steam can overwrite a file there with the cloud copy.",
        ok: "Save anyway",
      },
    ]);
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();

    answers.saveAnyway = true;
    await session().saveAs();
    expect(mockedIpc.saveAs).toHaveBeenCalledTimes(1);
  });
});

describe("Stellaris running", () => {
  const RUNNING = {
    title: "Save while the game is running?",
    question: expect.stringContaining("The game can save over this file"),
    ok: "Save anyway",
  };

  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
    withIssues([]);
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
  });

  it("a save asks while the game runs, and Cancel writes nothing", async () => {
    await edit();
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    answers.saveAnyway = false;
    await session().save();

    expect(asked.map(wording)).toEqual([RUNNING]);
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().gameAcknowledged).toBeNull();
    expect(session().checkingSave).toBe(false);
  });

  it("a second save while the first is still asking does nothing", async () => {
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    answers.saveAnyway = null;
    const first = session().save();
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());

    await session().save();
    await session().saveAs();
    session().answerSaveAnyway(true);
    await first;
    expect(asked).toHaveLength(1);
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().checkingSave).toBe(false);
  });

  it("two quick saves with the game closed write once", async () => {
    let lookup!: (pid: number | null) => void;
    mockedIpc.stellarisPid.mockReturnValueOnce(new Promise((r) => (lookup = r)));
    const first = session().save();
    await until(() => expect(mockedIpc.stellarisPid).toHaveBeenCalledTimes(1));

    await session().save();
    lookup(null);
    await first;
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("Save anyway holds for the same game, and a restarted game or another file asks again", async () => {
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    await session().save();
    await session().save();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);

    mockedIpc.stellarisPid.mockResolvedValue(5151);
    await session().save();
    expect(asked).toHaveLength(2);

    await session().openSave(OPEN_RESULT.path);
    withIssues([]);
    await session().save();
    expect(asked).toHaveLength(3);
    expect(mockedIpc.save).toHaveBeenCalledTimes(4);
  });

  it("Save as asks too, after the picker", async () => {
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    answers.saveAnyway = false;
    await session().saveAs();

    expect(asked.map(wording)).toEqual([RUNNING]);
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
  });

  it("a scenario never asks, since the game only reads it", async () => {
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    mockedIpc.openDocument.mockResolvedValueOnce(SCENARIO_RESULT);
    await session().requestOpen(SCENARIO_RESULT.path, { listings: null });
    withIssues([]);
    await session().save();

    expect(asked).toEqual([]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  const NO_ANSWER = new Error("no access");

  it.each([
    [
      "the game running",
      () => mockedIpc.stellarisPid.mockRejectedValue(NO_ANSWER),
      "Galaxy Forge couldn't check whether the game is running. The game can save over this file while it runs and undo your edits.",
    ],
    [
      "edits turned off",
      () => mockedIpc.turnedOffEdits.mockRejectedValue(NO_ANSWER),
      "Galaxy Forge couldn't check whether any of your edits are turned off. A turned off edit can damage the save.",
    ],
    [
      "an edit that crashed",
      () => mockedIpc.editCrashed.mockRejectedValue(NO_ANSWER),
      'Galaxy Forge couldn\'t check whether one of your changes is incomplete. To leave this file as it is, click Cancel and save a copy with "Save as…".',
    ],
  ])("a check for %s that fails asks", async (_, fails, question) => {
    fails();
    answers.saveAnyway = false;
    await session().save();
    expect(asked.map(wording)).toEqual([
      { title: "Save without this check?", question, ok: "Save anyway" },
    ]);
    expect(mockedIpc.save).not.toHaveBeenCalled();

    answers.saveAnyway = true;
    await session().save();
    expect(asked).toHaveLength(2);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });
});

describe("a file changed on disk", () => {
  const CHANGED = { kind: "changed_on_disk", message: detail("the file changed on disk") };

  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    mockedIpc.save.mockRejectedValueOnce(CHANGED);
  });

  /** Runs `start`, answers the dialog it raises, and waits for the save to settle. */
  async function answering(answer: ChangedOnDiskAnswer, start: () => Promise<void>) {
    const done = start();
    await until(() => expect(session().changedOnDiskPrompt).not.toBeNull());
    expect(session().error).toBeNull();
    expect(session().saving).toBe(false);
    session().answerChangedOnDisk(answer);
    await done;
    expect(session().changedOnDiskPrompt).toBeNull();
  }

  it("Overwrite saves again with force, and the save lands", async () => {
    const result = saveResult({ dirty: false });
    mockedIpc.save.mockResolvedValueOnce(result);
    await answering("overwrite", () => session().save());

    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
    expect(mockedIpc.save).toHaveBeenNthCalledWith(1);
    expect(mockedIpc.save).toHaveBeenNthCalledWith(2, true);
    expect(session().dirty).toBe(false);
    expect(session().lastSave).toEqual(result);
    expect(session().error).toBeNull();
  });

  it("Save As picks a path and writes there, leaving the changed file alone", async () => {
    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    mockedIpc.saveAs.mockResolvedValueOnce(
      saveResult({ path: "C:/saves/other.sav", dirty: false }),
    );
    await answering("save_as", () => session().save());

    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveAs).toHaveBeenCalledWith("C:/saves/other.sav");
    expect(session().path).toBe("C:/saves/other.sav");
    expect(session().dirty).toBe(false);
  });

  it("Cancel writes nothing and keeps the session dirty, with no error shown", async () => {
    await answering("cancel", () => session().save());

    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().lastSave).toBeNull();
    expect(session().error).toBeNull();
  });

  it("Ctrl+S or Save As while the prompt is open writes nothing", async () => {
    const done = session().save();
    await until(() => expect(session().changedOnDiskPrompt).not.toBeNull());

    await session().save();
    await session().saveAs();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
    expect(session().saving).toBe(false);
    expect(session().changedOnDiskPrompt).not.toBeNull();

    session().answerChangedOnDisk("cancel");
    await done;
  });

  it("a Save As onto the session's own changed file asks too, and Overwrite forces it", async () => {
    mockedIpc.save.mockReset();
    mockedIpc.saveDialog.mockResolvedValueOnce(OPEN_RESULT.path);
    mockedIpc.saveAs.mockRejectedValueOnce(CHANGED);
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ dirty: false }));
    await answering("overwrite", () => session().saveAs());

    expect(mockedIpc.saveAs).toHaveBeenNthCalledWith(1, OPEN_RESULT.path);
    expect(mockedIpc.saveAs).toHaveBeenNthCalledWith(2, OPEN_RESULT.path, true);
    expect(session().dirty).toBe(false);
  });
});
