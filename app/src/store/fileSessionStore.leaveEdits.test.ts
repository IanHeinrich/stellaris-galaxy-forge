import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BackupRow } from "../generated/BackupRow";
import type { DocumentKind } from "../generated/DocumentKind";
import type { Issue } from "../generated/Issue";
import type { OpenResult } from "../generated/OpenResult";
import type { SaveReply } from "../generated/SaveReply";
import { detail } from "../test/builders";
import { flush } from "../test/flush";
import { mockedIpc } from "../test/ipc";
import { askedTitles, questions } from "../test/questions";
import { later, until } from "../test/wait";
import { closeWindow } from "./app/closeWindow";
import { applyOp, redoStep, undoStep } from "./editor/editorEdits";
import { OPEN_RESULT, SCENARIO_RESULT, editResult, saveResult } from "./fixture";
import { useQuestionStore } from "./questionStore";
import { answers, edit, resetSession, session, withIssues } from "./sessionFixture";

const TITLE = "Save your changes to 2206.11.16.sav?";
const PATH = OPEN_RESULT.path;
const OTHER = "C:/mods/other.txt";
const DROPPED = "Your last change wasn't made because the open file was replaced first.";
const BACKUP = { path: `${PATH}.bak-20260101-000000` } as BackupRow;

const question = () => useQuestionStore.getState().asked?.question ?? null;
const move = () => applyOp({ type: "MoveSystem", system: 0, x: 2, y: 2 });
const destroy = vi.fn<() => Promise<void>>();

beforeEach(async () => {
  resetSession();
  destroy.mockReset();
  destroy.mockResolvedValue();
  mockedIpc.openDocument.mockImplementation(async (path) => ({ ...OPEN_RESULT, path }));
  mockedIpc.openBackupCopy.mockResolvedValue({ ...OPEN_RESULT, path: null });
  mockedIpc.newScenario.mockResolvedValue({ ...SCENARIO_RESULT, path: null });
  mockedIpc.documentKind.mockResolvedValue("scenario");
  mockedIpc.save.mockResolvedValue(saveResult());
  await session().openSave(PATH);
  await edit();
  withIssues([]);
  mockedIpc.openDocument.mockClear();
  mockedIpc.applyOp.mockClear();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  questions.mockReset();
});

/** Every way out of the open document, and whether it was taken. */
const WAYS: Record<string, { leave: () => Promise<unknown>; gone: () => boolean }> = {
  "closing the window": {
    leave: () => closeWindow(destroy),
    gone: () => destroy.mock.calls.length > 0,
  },
  close: { leave: () => session().close(), gone: () => session().status === "empty" },
  reload: {
    leave: () => session().reload(),
    gone: () => mockedIpc.openDocument.mock.calls.length > 0,
  },
  "opening another file": {
    leave: () => session().openPath(OTHER, "save", { listings: null }),
    gone: () => session().path === OTHER,
  },
  "a new scenario": {
    leave: () => session().newScenario("Nine Worlds", 500, 0),
    gone: () => mockedIpc.newScenario.mock.calls.length > 0,
  },
  "opening a backup as a copy": {
    leave: () => session().openCopy(PATH!, BACKUP),
    gone: () => mockedIpc.openBackupCopy.mock.calls.length > 0,
  },
};

describe.each(Object.keys(WAYS))("%s", (way) => {
  const { leave, gone } = WAYS[way];

  it("stays when an edit is asked for while Save writes the file", async () => {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(write.promise);
    questions.mockReturnValue("save");
    const leaving = leave();
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());
    const editing = move();
    await flush();
    // The shell holds its lock for the write, so the save answers first, with nothing unsaved.
    write.land(saveResult({ dirty: false }));
    await leaving;
    expect(await editing).toBe(true);
    expect(gone()).toBe(false);
    expect(session()).toMatchObject({ path: PATH, status: "ready", dirty: true });
    expect(askedTitles()).toEqual([TITLE]);
  });
});

it("tells the save on the way to a backup to leave that backup, and no later save", async () => {
  mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
  questions.mockReturnValue("save");
  await session().openCopy(PATH!, BACKUP);
  expect(mockedIpc.save).toHaveBeenCalledExactlyOnceWith(false, false, BACKUP.path);
  expect(mockedIpc.openBackupCopy).toHaveBeenCalledOnce();

  await session().openSave(PATH);
  await session().save();
  expect(mockedIpc.save).toHaveBeenLastCalledWith();
});

it("asks about an edit made while a save already running ends", async () => {
  const write = later<SaveReply>();
  mockedIpc.save.mockReturnValueOnce(write.promise);
  const saving = session().save();
  await until(() => expect(mockedIpc.save).toHaveBeenCalled());
  questions.mockReturnValue(null);
  const closing = closeWindow(destroy);
  await flush();
  const editing = move();
  write.land(saveResult({ dirty: false }));
  await Promise.all([saving, editing, closing]);
  expect(askedTitles()).toEqual([TITLE]);
  expect(destroy).not.toHaveBeenCalled();
  expect(session().dirty).toBe(true);
});

it("sends an edit asked for during a write only once the save has answered", async () => {
  const write = later<SaveReply>();
  mockedIpc.save.mockReturnValueOnce(write.promise);
  const saving = session().save();
  await until(() => expect(mockedIpc.save).toHaveBeenCalled());
  const editing = move();
  await flush();
  expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  write.land(saveResult({ dirty: false }));
  await Promise.all([saving, editing]);
  expect(session().dirty).toBe(true);
});

describe("an edit between Don't save and the file going", () => {
  /** Each open that still has something to find out once the player said to go without saving. */
  const OPENS: Record<string, (meanwhile: () => Promise<void>) => Promise<unknown>> = {
    "while the kind of the file is read": (meanwhile) => {
      mockedIpc.documentKind.mockImplementationOnce(async (): Promise<DocumentKind> => {
        await meanwhile();
        return "save";
      });
      return session().openPath(OTHER, "save", { listings: null });
    },
    "while the player picks a file": (meanwhile) => {
      mockedIpc.open.mockImplementationOnce(async () => {
        await meanwhile();
        return OTHER;
      });
      return session().pickAndOpen("save");
    },
    "while the player picks how to open it": async (meanwhile) => {
      mockedIpc.documentKind.mockResolvedValue("save");
      await session().requestOpen(OTHER, { listings: null });
      await meanwhile();
      await session().chooseOpenMode("save");
    },
  };

  it.each(Object.keys(OPENS))("is asked about: %s", async (when) => {
    questions.mockReturnValueOnce("discard").mockReturnValueOnce(null);
    await OPENS[when](async () => void (await move()));
    expect(askedTitles()).toEqual([TITLE, TITLE]);
    expect(mockedIpc.openDocument).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ path: PATH, status: "ready", dirty: true });
  });

  it.each(Object.keys(OPENS))("asks once when there was none: %s", async (when) => {
    questions.mockReturnValue("discard");
    await OPENS[when](async () => undefined);
    expect(askedTitles()).toEqual([TITLE]);
    expect(session()).toMatchObject({ path: OTHER, status: "ready" });
  });
});

describe("an edit asked for once the file is going", () => {
  it("waits while the window closes, and is made when it could not", async () => {
    questions.mockReturnValue("discard");
    let fail: () => void = () => undefined;
    destroy.mockReturnValueOnce(new Promise((_, reject) => (fail = () => reject(new Error("no")))));
    const closing = closeWindow(destroy);
    await until(() => expect(destroy).toHaveBeenCalled());
    const editing = move();
    await flush();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    fail();
    await expect(closing).rejects.toThrow("no");
    expect(await editing).toBe(true);
  });

  it.each([
    [
      "the document closes",
      () => {
        const closed = later<void>();
        mockedIpc.closeDocument.mockReturnValueOnce(closed.promise);
        return {
          going: session().close(),
          called: () => mockedIpc.closeDocument,
          land: () => closed.land(),
        };
      },
    ],
    [
      "a backup is read",
      () => {
        const read = later<OpenResult>();
        mockedIpc.openBackupCopy.mockReturnValueOnce(read.promise);
        return {
          going: session().openCopy(PATH!, BACKUP),
          called: () => mockedIpc.openBackupCopy,
          land: () => read.land({ ...OPEN_RESULT, path: null }),
        };
      },
    ],
    [
      "another file loads",
      () => {
        const read = later<OpenResult>();
        mockedIpc.openDocument.mockReturnValueOnce(read.promise);
        return {
          going: session().openScenario(OTHER),
          called: () => mockedIpc.openDocument,
          land: () => read.land({ ...OPEN_RESULT, path: OTHER }),
        };
      },
    ],
  ])("is never made to the next one: %s", async (_, start) => {
    questions.mockReturnValue("discard");
    const { going, called, land } = start();
    await until(() => expect(called()).toHaveBeenCalled());
    const editing = move();
    await flush();
    land();
    await going;
    expect(await editing).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(session().notice).toBe(DROPPED);
  });
});

describe("text still being typed", () => {
  afterEach(() => vi.unstubAllGlobals());

  /** A field with the caret, whose text is an edit once it loses it, as a page's fields do. */
  function typing(): void {
    class Field {
      tagName = "INPUT";
      isConnected = true;
      isContentEditable = false;
      closest = () => null;
      focus = () => undefined;
      blur = () => void move();
    }
    vi.stubGlobal("HTMLElement", Field);
    vi.stubGlobal("document", { activeElement: new Field() });
  }

  it("is asked about when the window closes", async () => {
    await session().save();
    questions.mockReturnValue(null);
    typing();
    await closeWindow(destroy);
    expect(askedTitles()).toEqual([TITLE]);
    expect(destroy).not.toHaveBeenCalled();
  });

  it("is in the file that is saved", async () => {
    const sent: string[] = [];
    mockedIpc.applyOp.mockImplementation(async () => (sent.push("edit"), editResult()));
    mockedIpc.save.mockImplementation(async () => (sent.push("save"), saveResult()));
    typing();
    await session().save();
    expect(sent).toEqual(["edit", "save"]);
  });
});

describe("a question about the document", () => {
  const LANDS: Record<string, () => Promise<unknown>> = {
    "an edit": move,
    "an undo": () => {
      mockedIpc.undo.mockResolvedValueOnce(editResult());
      return undoStep();
    },
    "a redo": () => {
      mockedIpc.redo.mockResolvedValueOnce(editResult());
      return redoStep();
    },
  };

  it.each(Object.keys(LANDS))("goes when %s lands under it", async (what) => {
    const closing = closeWindow(destroy);
    await until(() => expect(question()).not.toBeNull());
    await LANDS[what]();
    expect(question()).toBeNull();
    await closing;
    expect(destroy).not.toHaveBeenCalled();
  });

  const issue: Issue = {
    severity: "error",
    code: "lane_self",
    message: detail("something is wrong"),
    systems: [],
    note: false,
  };
  const SAVES: Record<
    string,
    { arm: () => void; up: "saveIssuesPrompt" | "saveAnywayPrompt" | "changedOnDiskPrompt" }
  > = {
    "new issues": {
      arm: () => {
        withIssues([issue]);
        answers.saveIssues = null;
      },
      up: "saveIssuesPrompt",
    },
    "the game running": {
      arm: () => {
        mockedIpc.stellarisPid.mockResolvedValue(4242);
        answers.saveAnyway = null;
      },
      up: "saveAnywayPrompt",
    },
    "the file having changed": {
      arm: () =>
        mockedIpc.save.mockRejectedValueOnce({ kind: "changed_on_disk", message: detail("newer") }),
      up: "changedOnDiskPrompt",
    },
  };

  it.each(Object.keys(SAVES))("a save asks goes too, and writes nothing: %s", async (what) => {
    const { arm, up } = SAVES[what];
    arm();
    const saving = session().save();
    await until(() => expect(session()[up]).not.toBeNull());
    mockedIpc.save.mockClear();
    await move();
    expect(session()[up]).toBeNull();
    await saving;
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().checkingSave).toBe(false);
  });

  it("a save asks waits for the edit on its way", async () => {
    const applied = later<ReturnType<typeof editResult>>();
    mockedIpc.applyOp.mockReturnValueOnce(applied.promise);
    mockedIpc.stellarisPid.mockResolvedValue(4242);
    const editing = move();
    const saving = session().save();
    await flush();
    expect(session().saveAnywayPrompt).toBeNull();
    applied.land(editResult());
    await Promise.all([editing, saving]);
    expect(mockedIpc.save).toHaveBeenCalledOnce();
  });
});
