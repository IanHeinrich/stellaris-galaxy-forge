import { beforeEach, describe, expect, it } from "vitest";

import type { SaveReply } from "../../generated/SaveReply";
import { backupRow, detail } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { askedTitles, questions } from "../../test/questions";
import { later, until } from "../../test/wait";
import { OPEN_RESULT, saveResult } from "../fixture";
import { answers, asked, edit, resetSession, session, wording } from "../sessionFixture";
import { restoreBackup } from "./fileSessionStore.restore";

const PATH = OPEN_RESULT.path;
const BACKUP = backupRow(["Moved Sol"]);
const TITLE = "Save your changes to 2206.11.16.sav?";

beforeEach(async () => {
  resetSession();
  mockedIpc.missingPaths.mockResolvedValue([]);
  mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
  mockedIpc.restoreBackup.mockResolvedValue({ written: true, opened: OPEN_RESULT });
  await session().openSave(PATH);
  await edit();
  questions.mockClear();
});

describe("restoring over the open file with unsaved changes", () => {
  it.each([
    ["Cancel", null, 0, []],
    ["Don't save", "discard", 0, [[PATH, BACKUP.path, true]]],
    ["Save", "save", 1, [[PATH, BACKUP.path, false]]],
  ] as const)("%s", async (_button, reply, writes, restores) => {
    questions.mockReturnValue(reply);
    const note = await restoreBackup(PATH, BACKUP);
    expect(asked.map((prompt) => wording(prompt).title)).toEqual(["Restore this backup?"]);
    expect(wording(asked[0]).question).not.toContain("unsaved changes");
    expect(askedTitles()).toEqual([TITLE]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(writes);
    expect(mockedIpc.restoreBackup.mock.calls).toEqual(restores);
    expect(session().dirty).toBe(reply === null);
    expect(note === null).toBe(reply === null);
  });

  it("asks nothing of the changes once the player cancels the restore", async () => {
    answers.saveAnyway = false;
    expect(await restoreBackup(PATH, BACKUP)).toBeNull();
    expect(questions).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
  });

  it("puts nothing back when the save fails", async () => {
    questions.mockReturnValue("save");
    mockedIpc.save.mockRejectedValueOnce({ kind: "io", message: detail("disk full") });
    expect(await restoreBackup(PATH, BACKUP)).toBeNull();
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(session()).toMatchObject({
      dirty: true,
      saveError: "The last save failed: disk full",
    });
  });

  it("keeps the backup from being deleted by the save on the way", async () => {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(write.promise);
    questions.mockReturnValue("save");
    const restoring = restoreBackup(PATH, BACKUP);
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());
    expect(mockedIpc.save).toHaveBeenCalledWith(false, false, BACKUP.path);
    write.land(saveResult({ dirty: false }));
    await restoring;
    expect(session().wantedBackup).toBeNull();
  });
});
