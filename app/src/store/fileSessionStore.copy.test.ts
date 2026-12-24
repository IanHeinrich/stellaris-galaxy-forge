import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { EditResult } from "../generated/EditResult";
import type { Op } from "../generated/Op";
import type { OpenResult } from "../generated/OpenResult";
import type { Restored } from "../generated/Restored";
import { documentName } from "../lib/backups";
import { backupRow, detail, paintModView } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { later, until } from "../test/wait";
import { getPaintLayer, useFileSessionStore } from "./fileSessionStore";
import { restoreBackup, restoreCopy } from "./fileSessionStore.restore";
import { editResult, OPEN_RESULT, SCENARIO_RESULT, saveResult } from "./fixture";
import { useEditorStore } from "./editorStore";
import { useGalaxyStore } from "./galaxyStore";
import { useLayoutStore } from "./layoutStore";
import { useRecentsStore } from "./recentsStore";
import {
  answers,
  asked,
  edit,
  listen,
  resetSession,
  session,
  withIssues,
  withPaintMod,
  wording,
} from "./sessionFixture";

const FILE = OPEN_RESULT.path;
const BACKUP = backupRow(["Moved Sol"]);
const SCENARIO_BACKUP = backupRow([], { holds: { kind: "scenario" } });
const MOVE: Op = { type: "MoveSystem", system: 0, x: 1, y: 1 };
const RESTORED_NAME = "C:/saves/test/2206.11.16 restored.sav";

const recents = () => useRecentsStore.getState().recents.map((r) => r.path);

/** Opens a copy of a backup of `result`'s file, or of the sample save's. */
async function openCopy(result: OpenResult & { path: string } = OPEN_RESULT) {
  mockedIpc.openBackupCopy.mockResolvedValueOnce({ ...result, path: null });
  const backup = result.kind === "save" ? BACKUP : SCENARIO_BACKUP;
  return session().openCopy(result.path, backup);
}

beforeEach(() => {
  resetSession();
  mockedIpc.missingPaths.mockResolvedValue([]);
  mockedIpc.restoreBackup.mockResolvedValue({ written: true, opened: null });
});

describe("a copy of a backup", () => {
  it("opens clean, named for its file and version, and is not listed in Recent", async () => {
    expect(await openCopy()).toBe(true);

    expect(mockedIpc.openBackupCopy).toHaveBeenCalledExactlyOnceWith(FILE, BACKUP.path);
    expect(session()).toMatchObject({
      status: "ready",
      path: null,
      dirty: false,
      copy: { file: FILE, backup: BACKUP },
    });
    expect(documentName(session())).toMatch(/^2206\.11\.16\.sav, replaced .*2020, /);
    expect(recents()).toEqual([]);
    await session().close();
    expect(mockedIpc.confirm).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ status: "empty", copy: null });
  });

  it("asks before it replaces unsaved edits, and before its own are replaced", async () => {
    await session().openSave(FILE);
    await edit();
    mockedIpc.confirm.mockResolvedValueOnce(false);
    expect(await openCopy()).toBe(false);
    expect(session()).toMatchObject({ path: FILE, dirty: true });

    mockedIpc.confirm.mockResolvedValueOnce(true);
    expect(await openCopy()).toBe(true);
    await edit();
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await session().close();
    const [question, options] = mockedIpc.confirm.mock.calls.at(-1)!;
    expect(question).toBe("Discard unsaved changes?");
    expect(options).toMatchObject({ title: documentName(session()) });
    expect(session().copy).not.toBeNull();
  });

  it("does not open while a save is running", async () => {
    await session().openSave(FILE);
    for (const busy of ["saving", "checkingSave", "rereading"] as const) {
      useFileSessionStore.setState({ [busy]: true });
      expect(await openCopy()).toBe(false);
      useFileSessionStore.setState({ [busy]: false });
    }
    expect(mockedIpc.openBackupCopy).not.toHaveBeenCalled();
  });

  it("does nothing on Reload, which has no file to read", async () => {
    await openCopy();
    await session().reload();
    expect(mockedIpc.openDocument).not.toHaveBeenCalled();
    expect(session().copy).not.toBeNull();
  });

  it("is for the Paint a Galaxy mod when its file is in the mod's folder", async () => {
    await withPaintMod(paintModView({ scenarios_dir: "C:/mods/map/setup_scenarios" }));
    await openCopy(SCENARIO_RESULT);
    expect(getPaintLayer()).toBe(true);
    await openCopy({ ...SCENARIO_RESULT, path: "C:/elsewhere/my_galaxy.txt" });
    expect(getPaintLayer()).toBe(false);
  });
});

describe("a copy that can't be opened", () => {
  const why = { kind: "io", message: detail("Damaged.") };

  it("leaves the open document, its edits and its undo history as they were", async () => {
    await session().openSave(FILE);
    await edit();
    const { history } = useEditorStore.getState();
    const galaxy = useGalaxyStore.getState().galaxy;
    const before = { ...session() };
    mockedIpc.openBackupCopy.mockRejectedValueOnce(why);
    await expect(session().openCopy(FILE, BACKUP)).rejects.toBe(why);

    expect(mockedIpc.confirm).toHaveBeenCalledOnce();
    expect(mockedIpc.closeDocument).not.toHaveBeenCalled();
    expect({ ...session() }).toEqual(before);
    expect(useEditorStore.getState().history).toBe(history);
    expect(useGalaxyStore.getState().galaxy).toBe(galaxy);
    await edit();
    expect(session().dirty).toBe(true);
  });

  it("leaves nothing open when nothing was", async () => {
    mockedIpc.openBackupCopy.mockRejectedValueOnce(why);
    await expect(session().openCopy(FILE, BACKUP)).rejects.toBe(why);
    expect(session()).toMatchObject({ status: "empty", loadingName: null, progress: null });
  });

  it("reads no change to the open file until it is answered, and then looks again", async () => {
    mockedIpc.openDocument.mockResolvedValueOnce(SCENARIO_RESULT);
    await session().openScenario(SCENARIO_RESULT.path);
    const refused = later<Error>();
    mockedIpc.openBackupCopy.mockImplementationOnce(async () => {
      throw await refused.promise;
    });
    const opening = session().openCopy(SCENARIO_RESULT.path, SCENARIO_BACKUP);
    await until(() => expect(mockedIpc.openBackupCopy).toHaveBeenCalled());
    const changed = { path: SCENARIO_RESULT.path, change: "changed", dirty: false } as const;
    await session().noteDiskChange(changed);
    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();

    mockedIpc.checkDocumentOnDisk.mockResolvedValueOnce(changed);
    mockedIpc.reloadDocument.mockResolvedValueOnce(SCENARIO_RESULT);
    refused.land(new Error("damaged"));
    await expect(opening).rejects.toThrow("damaged");
    await until(() => expect(mockedIpc.reloadDocument).toHaveBeenCalledOnce());
  });

  it("shows its progress and lets nothing else open until it is answered", async () => {
    await session().openSave(FILE);
    mockedIpc.openDocument.mockClear();
    const opened = later<OpenResult>();
    mockedIpc.openBackupCopy.mockReturnValueOnce(opened.promise);
    const opening = session().openCopy(FILE, BACKUP);
    await until(() => expect(mockedIpc.openBackupCopy).toHaveBeenCalled());
    listen.progress?.({ phase: "read", fraction: 0.5 });

    expect(session()).toMatchObject({ status: "ready", path: FILE });
    expect(session().loadingName).toMatch(/^2206\.11\.16\.sav, replaced /);
    expect(session().progress?.fraction).toBe(0.5);
    expect(await session().openSave(FILE)).toBe(false);
    expect(await openCopy()).toBe(false);
    await session().save();
    expect(await restoreBackup(FILE, BACKUP)).toBeNull();
    expect(mockedIpc.openDocument).not.toHaveBeenCalled();
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();

    opened.land({ ...OPEN_RESULT, path: null });
    expect(await opening).toBe(true);
    expect(session()).toMatchObject({ path: null, progress: null, loadingName: null });
  });
});

describe("saving a copy", () => {
  it.each([
    [OPEN_RESULT, RESTORED_NAME],
    [SCENARIO_RESULT, "C:/mods/map/setup_scenarios/my_galaxy restored.txt"],
  ])("offers a new name beside its file: %#", async (result, name) => {
    await openCopy(result);
    mockedIpc.saveDialog.mockResolvedValueOnce(null);
    await session().save();

    expect(mockedIpc.saveDialog.mock.calls[0][0]).toMatchObject({ defaultPath: name });
    expect(mockedIpc.saveAs).not.toHaveBeenCalled();
    expect(session().copy).not.toBeNull();
  });

  it("makes it an ordinary open document, listed in Recent", async () => {
    await openCopy();
    await edit();
    mockedIpc.saveDialog.mockResolvedValueOnce(RESTORED_NAME);
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: RESTORED_NAME }));
    await session().save();

    expect(mockedIpc.saveAs).toHaveBeenCalledExactlyOnceWith(RESTORED_NAME);
    expect(session()).toMatchObject({ path: RESTORED_NAME, copy: null, dirty: false });
    expect(documentName(session())).toBe("2206.11.16 restored.sav");
    expect(recents()).toEqual([RESTORED_NAME]);
  });

  it("asks what any save asks, and stays a copy when one is refused", async () => {
    await openCopy();
    await edit();
    withIssues(OPEN_RESULT.issues);
    mockedIpc.stellarisPid.mockResolvedValue(42);
    mockedIpc.isCloudSave.mockResolvedValue(true);
    mockedIpc.saveDialog.mockResolvedValueOnce(RESTORED_NAME);
    const message = detail("Pick a name that isn't a backup's.");
    mockedIpc.saveAs.mockRejectedValueOnce({ kind: "io", message });
    await session().saveAs();

    expect(asked.map((prompt) => prompt.title)).toEqual([
      "status.cloud_save.title",
      "status.game_running.title",
    ]);
    expect(session()).toMatchObject({ path: null, dirty: true });
    expect(session().saveError).toBe("The last save failed: Pick a name that isn't a backup's.");
    expect(session().copy).not.toBeNull();
    expect(recents()).toEqual([]);
  });

  it("offers a name of its own for a copy with a broken link, and one in the mod's folder", async () => {
    await openCopy();
    await edit();
    mockedIpc.saveDialog.mockResolvedValueOnce(RESTORED_NAME).mockResolvedValueOnce(null);
    mockedIpc.saveAs.mockResolvedValueOnce({ outcome: "links_broken", findings: [] });
    await session().save();
    expect(mockedIpc.saveDialog.mock.calls[1][0]).toMatchObject({
      defaultPath: "C:/saves/test/2206.11.16 restored copy.sav",
    });

    await withPaintMod(paintModView({ scenarios_dir: "C:/mods/pag" }));
    mockedIpc.confirm.mockResolvedValueOnce(true);
    await openCopy(SCENARIO_RESULT);
    mockedIpc.saveDialog.mockResolvedValueOnce(null);
    await session().saveIntoPaintMod();
    expect(mockedIpc.saveDialog.mock.calls[2][0]).toMatchObject({
      defaultPath: "C:/mods/pag/my_galaxy restored.txt",
    });
  });
});

describe("Restore this version…", () => {
  it("asks as the backup's row does, then opens the restored file", async () => {
    await openCopy();
    useLayoutStore.getState().showOpenDialog();
    await restoreCopy();

    expect(wording(asked[0])).toMatchObject({ title: "Restore this backup?", ok: "Restore" });
    expect(wording(asked[0]).question).toMatch(
      /^2206\.11\.16\.sav goes back to the version replaced .*2020.*\n\nThe file as it is now becomes/,
    );
    expect(mockedIpc.restoreBackup).toHaveBeenCalledExactlyOnceWith(FILE, BACKUP.path, false);
    expect(mockedIpc.openDocument).toHaveBeenCalledExactlyOnceWith(FILE);
    expect(session()).toMatchObject({ status: "ready", path: FILE, copy: null });
    expect(session().notice).toMatch(/^Restored 2206\.11\.16\.sav to the version replaced /);
    expect(recents()).toEqual([FILE]);
    expect(useLayoutStore.getState().openDialog).toBe(false);
  });

  it("writes nothing after Cancel, or once the copy has edits, and works again once they are undone", async () => {
    await openCopy();
    answers.saveAnyway = false;
    await restoreCopy();
    answers.saveAnyway = true;
    await edit();
    await restoreCopy();
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(session().copy).not.toBeNull();

    mockedIpc.undo.mockResolvedValueOnce(
      editResult({ dirty: false, history: { undo: [], redo: [] } }),
    );
    await useEditorStore.getState().undo();
    await restoreCopy();
    expect(mockedIpc.restoreBackup).toHaveBeenCalledOnce();
  });

  it("puts a missing file back without promising a backup of it", async () => {
    await openCopy();
    mockedIpc.missingPaths.mockResolvedValue([FILE]);
    await restoreCopy();
    expect(wording(asked[0]).question).not.toContain("becomes a backup");
    expect(session().path).toBe(FILE);
  });

  it("says which checks failed, and promises no backup then", async () => {
    await openCopy();
    const why = new Error("no access");
    mockedIpc.missingPaths.mockRejectedValue(why);
    mockedIpc.stellarisPid.mockRejectedValue(why);
    mockedIpc.isCloudSave.mockRejectedValue(why);
    answers.saveAnyway = false;
    await restoreCopy();
    const [, ...more] = wording(asked[0]).question.split("\n\n");
    expect(more).toEqual([
      "Galaxy Forge couldn't check whether the file is still there. If it is, it becomes a backup, so you can restore it again.",
      "Galaxy Forge couldn't check whether Stellaris is running. Stellaris can save over this file while it runs.",
      "Galaxy Forge couldn't check whether this file is in Steam's cloud folder. Steam can overwrite a file there.",
    ]);
  });

  it("keeps the copy open and says how to keep it when its backup is gone", async () => {
    await openCopy();
    const why = detail("The system cannot find the file specified. (os error 2)");
    mockedIpc.restoreBackup.mockRejectedValueOnce({ kind: "not_found", message: why });
    await restoreCopy();

    expect(session().error).toBe(
      "This backup is no longer there, so nothing was changed. Save this copy if you want to keep it.",
    );
    expect(session()).toMatchObject({ status: "ready", saving: false });
    expect(session().copy).not.toBeNull();
    expect(mockedIpc.openDocument).not.toHaveBeenCalled();
  });

  it("asks before it closes an edit made while the file was being written", async () => {
    await openCopy();
    const restored = later<Restored>();
    const applied = later<EditResult>();
    mockedIpc.restoreBackup.mockReturnValueOnce(restored.promise);
    mockedIpc.applyOp.mockReturnValueOnce(applied.promise);
    const restoring = restoreCopy();
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    const editing = useEditorStore.getState().applyOp(MOVE);
    mockedIpc.confirm.mockResolvedValueOnce(false);
    // The shell answers the edit only once the restore lets go of the session.
    restored.land({ written: true, opened: null });
    await until(() => expect(session().saving).toBe(false));
    applied.land(editResult());
    await Promise.all([restoring, editing]);

    expect(mockedIpc.confirm).toHaveBeenCalledOnce();
    expect(mockedIpc.openDocument).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ path: null, dirty: true });
    expect(session().notice).toMatch(/^Restored /);
  });

  it("leaves a document opened meanwhile alone", async () => {
    await openCopy();
    let land: () => void = () => undefined;
    mockedIpc.restoreBackup.mockReturnValueOnce(
      new Promise((resolve) => (land = () => resolve({ written: true, opened: null }))),
    );
    const restoring = restoreCopy();
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    const other = "C:/saves/void/2300.01.01.sav";
    mockedIpc.openDocument.mockResolvedValueOnce({ ...OPEN_RESULT, path: other });
    await session().openSave(other);
    land();
    await restoring;
    expect(session().path).toBe(other);
  });
});
