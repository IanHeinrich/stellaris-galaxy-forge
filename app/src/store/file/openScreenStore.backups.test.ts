import { beforeEach, describe, expect, it } from "vitest";

import type { BackupRow } from "../../generated/BackupRow";
import type { EditResult } from "../../generated/EditResult";
import type { OpenResult } from "../../generated/OpenResult";
import { recentKey } from "../../lib/openRows";
import { backupRow, campaignSave, detail, saveMeta, TERRAN } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { later, until } from "../../test/wait";
import { applyOp } from "../editor/editorEdits";
import { useEditorStore } from "../editorStore";
import { editResult, OPEN_RESULT, saveResult } from "../fixture";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useIssuesStore } from "../issuesStore";
import { useLayoutStore } from "../app/layoutStore";
import { showFileBackups } from "./openScreenStore";
import { listed, screen } from "./openScreenStore.fixture";
import { useRecentsStore } from "./recentsStore";
import { answers, asked, edit, listen, resetSession, session, wording } from "../sessionFixture";
import { questions } from "../../test/questions";

const FILE = campaignSave().path;
const OTHER = "C:/saves/void/2300.01.01.sav";
const BACKUP = backupRow(["Moved Sol"]);
const UNDO = backupRow([], { path: `${BACKUP.path}-1`, replaced: "2020-12-09T08:00:00" });

/** The sample save as the backup holds it: system 3 is not there yet. */
const RESTORED: OpenResult = {
  ...OPEN_RESULT,
  galaxy: {
    ...OPEN_RESULT.galaxy,
    systems: OPEN_RESULT.galaxy.systems.filter((s) => s.id !== 3),
  },
};

const DROPPED = "Your last change wasn't made because the open file was replaced first.";

/** What the last restore asked, as one text. */
const question = () => wording(asked.at(-1)!).question;

beforeEach(() => {
  resetSession();
  answers.saveAnyway = true;
  asked.length = 0;
  mockedIpc.listCampaigns.mockResolvedValue([TERRAN]);
  mockedIpc.listCampaignSaves.mockResolvedValue([campaignSave()]);
  mockedIpc.listScenarios.mockResolvedValue(listed([]));
  mockedIpc.missingPaths.mockResolvedValue([]);
  mockedIpc.listBackups.mockResolvedValue([BACKUP]);
  mockedIpc.restoreBackup.mockResolvedValue({ written: true, opened: null });
});

describe("the shown file's backups", () => {
  it("drops a list that lands after another file was selected", async () => {
    const late = later<BackupRow[]>();
    mockedIpc.listBackups.mockReturnValueOnce(late.promise);
    const first = screen().showBackups(FILE);
    mockedIpc.listBackups.mockResolvedValueOnce([UNDO]);
    await screen().showBackups(OTHER);

    late.land([BACKUP]);
    await first;
    expect(screen().backups).toEqual({ path: OTHER, rows: [UNDO], note: null, wanted: false });
  });

  it("are listed anew for a file whose name differs only in case, another file on Linux", async () => {
    await screen().showBackups("/scenarios/Spiral.txt");
    mockedIpc.listBackups.mockResolvedValueOnce([UNDO]);
    await screen().showBackups("/scenarios/spiral.txt");
    expect(screen().backups).toMatchObject({ path: "/scenarios/spiral.txt", rows: [UNDO] });
  });

  it("drops a list that lands after a newer one of the same file", async () => {
    const late = later<BackupRow[]>();
    mockedIpc.listBackups.mockReturnValueOnce(late.promise);
    const first = screen().showBackups(FILE);
    mockedIpc.listBackups.mockResolvedValueOnce([UNDO, BACKUP]);
    await screen().rereadBackups();

    late.land([BACKUP]);
    await first;
    expect(screen().backups?.rows).toEqual([UNDO, BACKUP]);
  });
});

describe("a restore the player refuses or that has to wait", () => {
  beforeEach(() => screen().showBackups(FILE));

  it("writes nothing and says nothing after Cancel", async () => {
    answers.saveAnyway = false;
    await screen().restore(BACKUP);

    expect(asked).toHaveLength(1);
    expect(asked[0].focus).toBe("cancel");
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(screen().backups?.note).toBeNull();
    expect(session()).toMatchObject({ saving: false, checkingSave: false });
  });

  it("asks nothing and writes nothing while a save is running", async () => {
    await session().openSave(OPEN_RESULT.path);
    const save = later<ReturnType<typeof saveResult>>();
    mockedIpc.save.mockReturnValueOnce(save.promise);
    const saving = session().save();
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());

    await screen().restore(BACKUP);
    expect(asked).toEqual([]);
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    save.land(saveResult({ dirty: false }));
    await saving;
  });

  it("holds a save off while it asks and while it writes", async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    answers.saveAnyway = null;
    const written = later<{ written: boolean; opened: null }>();
    mockedIpc.restoreBackup.mockReturnValueOnce(written.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
    await session().save();
    session().answerSaveAnyway(true);
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    listen.progress?.({ phase: "write", fraction: 0.5 });
    expect(session()).toMatchObject({ saving: true, progress: { fraction: 0.5 } });
    await session().save();
    expect(mockedIpc.save).not.toHaveBeenCalled();

    written.land({ written: true, opened: null });
    await restoring;
    expect(session()).toMatchObject({ saving: false, progress: null });
  });
});

describe("restoring a file that didn't open", () => {
  const failed = { error: "Damaged.", failedOpen: { why: "Damaged." } };

  beforeEach(async () => {
    mockedIpc.openDocument.mockRejectedValueOnce({ kind: "format", message: detail("Damaged.") });
    await session().openSave(FILE);
    expect(session()).toMatchObject(failed);
  });

  it("takes the failure down once the file is written", async () => {
    await screen().showBackups(FILE);
    mockedIpc.restoreBackup.mockResolvedValueOnce({ written: true, opened: null });
    await screen().restore(BACKUP);

    expect(session()).toMatchObject({ error: null, errorKind: null, failedOpen: null });
  });

  it("leaves it when the restore fails or changes nothing", async () => {
    await screen().showBackups(FILE);
    mockedIpc.restoreBackup.mockRejectedValueOnce({ kind: "io", message: detail("In use.") });
    await screen().restore(BACKUP);
    expect(session()).toMatchObject(failed);

    mockedIpc.restoreBackup.mockResolvedValueOnce({ written: false, opened: null });
    await screen().restore(BACKUP);
    expect(session()).toMatchObject(failed);
  });

  it("leaves it when another file is restored", async () => {
    await screen().showBackups(OTHER);
    mockedIpc.restoreBackup.mockResolvedValueOnce({ written: true, opened: null });
    await screen().restore(BACKUP);

    expect(session()).toMatchObject(failed);
  });
});

describe("a backup that can't be restored", () => {
  beforeEach(() => screen().showBackups(FILE));

  it("says why a damaged one was refused, over the backups and not in the status bar", async () => {
    mockedIpc.restoreBackup.mockRejectedValueOnce({ kind: "io", message: detail("Damaged.") });
    await screen().restore(BACKUP);

    expect(screen().backups?.note).toEqual({ message: "Damaged.", refused: true });
    expect(session()).toMatchObject({ error: null, saving: false });
  });

  it("lists again once one turns out to be gone", async () => {
    const why = detail("The system cannot find the file specified. (os error 2)");
    mockedIpc.restoreBackup.mockRejectedValueOnce({ kind: "not_found", message: why });
    mockedIpc.listBackups.mockResolvedValue([]);
    await screen().restore(BACKUP);

    const message = "This backup is no longer there, so nothing was changed.";
    expect(screen().backups).toMatchObject({ rows: [], note: { message, refused: true } });
  });
});

describe("a restore", () => {
  it("says what it does, then lists the backups and the saves again", async () => {
    useRecentsStore.setState({
      recents: [
        { kind: "save", path: FILE, title: "T", subtitle: "2300.01.01", systems: 9, openedAt: 1 },
      ],
    });
    await screen().load();
    await screen().showBackups(FILE);
    mockedIpc.listBackups.mockResolvedValue([UNDO, BACKUP]);
    const older = campaignSave({ meta: saveMeta({ date: "2200.01.01" }) });
    mockedIpc.listCampaignSaves.mockResolvedValue([older]);
    await screen().restore(BACKUP);

    expect(question()).toMatch(
      /^2206\.11\.16\.sav goes back to the version replaced .*2020.*\.\n\nThe file as it is now becomes a backup, so you can restore it again\.$/,
    );
    expect(wording(asked[0])).toMatchObject({ title: "Restore this backup?", ok: "Restore" });
    expect(mockedIpc.restoreBackup).toHaveBeenCalledExactlyOnceWith(FILE, BACKUP.path, false);
    expect(screen().backups?.rows).toEqual([UNDO, BACKUP]);
    expect(screen().backups?.note?.message).toMatch(
      /^Restored 2206\.11\.16\.sav to the version replaced .*\.$/,
    );
    expect(screen().files[TERRAN.dir]).toEqual([older]);
    const recent = useRecentsStore.getState().recents[0];
    expect(recent).toMatchObject({ title: "Terran Federation", openedAt: 1 });
    expect(recent.subtitle).toContain("Terran Federation · 2206.11.16");
    expect(recent.systems).toBeUndefined();

    await screen().showBackups(OTHER);
    expect(screen().backups?.note).toBeNull();
  });

  it("says so when the file already matches", async () => {
    await screen().showBackups(FILE);
    mockedIpc.restoreBackup.mockResolvedValueOnce({ written: false, opened: null });
    await screen().restore(BACKUP);
    const message = "2206.11.16.sav already matches this backup.";
    expect(screen().backups?.note).toEqual({ message, refused: false });
  });

  it("warns of Stellaris and Steam Cloud, and promises no backup of a missing file", async () => {
    await screen().showBackups(FILE);
    mockedIpc.stellarisPid.mockResolvedValue(42);
    mockedIpc.isCloudSave.mockResolvedValue(true);
    mockedIpc.missingPaths.mockResolvedValue([FILE]);
    await screen().restore(BACKUP);

    expect(question()).toContain("Stellaris is running and can save over this file.");
    expect(question()).toContain("In Steam's cloud folder:");
    expect(question()).not.toContain("becomes a backup");
    expect(question()).not.toContain("Save anyway?");
  });

  it("gives a scenario no warning of the game, which only reads it", async () => {
    await screen().showBackups("C:/mods/a/map/setup_scenarios/a.txt");
    mockedIpc.stellarisPid.mockResolvedValue(42);
    await screen().restore(backupRow([], { holds: { kind: "scenario" } }));
    expect(question()).not.toContain("Stellaris is running");
  });

  it("leaves another open document and its edits alone", async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    const { galaxy } = useGalaxyStore.getState();
    await screen().showBackups(OTHER);
    await screen().restore(BACKUP);

    expect(question()).not.toContain("unsaved changes");
    expect(mockedIpc.restoreBackup).toHaveBeenCalledWith(OTHER, BACKUP.path, false);
    expect(session().dirty).toBe(true);
    expect(useGalaxyStore.getState().galaxy).toBe(galaxy);
  });
});

describe("restoring the open file", () => {
  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    await screen().showBackups(OPEN_RESULT.path);
    mockedIpc.restoreBackup.mockResolvedValue({ written: true, opened: RESTORED });
  });

  it("warns that the edits go, then shows the restored file with its history started again", async () => {
    useEditorStore.setState({ selection: [2, 3] });
    useFileSessionStore.setState({
      savedAt: 1,
      notice: "Saved.",
      pausedSave: { count: 1, keys: [], resume: async () => undefined },
    });
    await screen().restore(BACKUP);

    expect(question()).toContain("Your unsaved changes to this file are lost.");
    expect(mockedIpc.restoreBackup.mock.calls[0][2]).toBe(true);
    expect(session()).toMatchObject({
      status: "ready",
      dirty: false,
      lastSave: null,
      savedAt: null,
      pausedSave: null,
      notice: null,
    });
    expect(useGalaxyStore.getState().systems.has(3)).toBe(false);
    expect(useEditorStore.getState().selection).toEqual([2]);
    expect(useEditorStore.getState().history).toEqual({ undo: [], redo: [] });
  });

  it("lists the file in Recent as it reads now", async () => {
    const title = "Kel Federation";
    const meta = saveMeta({ name: title, date: "2200.01.01" });
    mockedIpc.restoreBackup.mockResolvedValue({
      written: true,
      opened: { ...RESTORED, title, meta },
    });
    await screen().restore(BACKUP);

    const recent = useRecentsStore.getState().recents[0];
    expect(recent).toMatchObject({ title, systems: RESTORED.galaxy.systems.length });
    expect(recent.subtitle).toContain("Kel Federation · 2200.01.01");
  });

  it("waits for a reload under way, whose answer would put the replaced file back", async () => {
    const reread = later<OpenResult & { path: string }>();
    mockedIpc.reloadDocument.mockReturnValueOnce(reread.promise);
    await session().noteDiskChange({ path: OPEN_RESULT.path, change: "changed", dirty: true });
    const reloading = session().answerDiskChange("reload");
    await screen().restore(BACKUP);
    await session().save();
    expect(asked).toEqual([]);
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(mockedIpc.save).not.toHaveBeenCalled();

    reread.land(OPEN_RESULT);
    await reloading;
    await screen().restore(BACKUP);
    expect(useGalaxyStore.getState().systems.has(3)).toBe(false);
  });

  it("is not tried when the file starts to be read again while the question is up", async () => {
    answers.saveAnyway = null;
    const reread = later<OpenResult & { path: string }>();
    mockedIpc.reloadDocument.mockReturnValueOnce(reread.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
    await session().noteDiskChange({ path: OPEN_RESULT.path, change: "changed", dirty: true });
    const reloading = session().answerDiskChange("reload");
    session().answerSaveAnyway(true);
    reread.land(OPEN_RESULT);
    await Promise.all([reloading, restoring]);
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(session().checkingSave).toBe(false);
  });

  it("keeps the document and its edits when the backup is refused", async () => {
    mockedIpc.restoreBackup.mockRejectedValueOnce({ kind: "io", message: detail("Damaged.") });
    await screen().restore(BACKUP);

    expect(session().dirty).toBe(true);
    expect(useGalaxyStore.getState().systems.has(3)).toBe(true);
    expect(useEditorStore.getState().history.undo).not.toEqual([]);
  });

  it("leaves a document opened meanwhile alone", async () => {
    const written = later<{ written: boolean; opened: OpenResult }>();
    mockedIpc.restoreBackup.mockReturnValueOnce(written.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    mockedIpc.openDocument.mockResolvedValueOnce({ ...OPEN_RESULT, path: OTHER });
    await session().openSave(OTHER);
    written.land({ written: true, opened: RESTORED });
    await restoring;

    expect(session().path).toBe(OTHER);
    expect(useGalaxyStore.getState().systems.has(3)).toBe(true);
  });

  it("drops an edit, an undo and a redo asked for while it writes, and says so", async () => {
    const written = later<{ written: boolean; opened: OpenResult }>();
    mockedIpc.restoreBackup.mockReturnValueOnce(written.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    mockedIpc.applyOp.mockClear();
    const { undo, redo, undoTo, redoTo } = useEditorStore.getState();
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const stepping = [undo(), redo(), undoTo(0), redoTo(9)];

    written.land({ written: true, opened: RESTORED });
    await Promise.all([restoring, ...stepping]);
    expect(await editing).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(mockedIpc.undo).not.toHaveBeenCalled();
    expect(mockedIpc.redo).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ dirty: false, notice: DROPPED });

    await edit();
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
    expect(session().dirty).toBe(true);
  });

  it("leaves an edit asked for meanwhile to be made when the backup is refused", async () => {
    const tried = later<void>();
    mockedIpc.restoreBackup.mockImplementationOnce(async () => {
      await tried.promise;
      throw { kind: "io", message: detail("Damaged.") };
    });
    const restoring = screen().restore(BACKUP);
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    mockedIpc.applyOp.mockClear();
    const editing = edit();
    tried.land();
    await Promise.all([restoring, editing]);
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
  });

  it("drops an edit still waiting when another document opens", async () => {
    mockedIpc.applyOp.mockClear();
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const first = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const second = applyOp({ type: "MoveSystem", system: 0, x: 2, y: 2 });
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalled());
    mockedIpc.openDocument.mockResolvedValueOnce({ ...OPEN_RESULT, path: OTHER });
    await session().openSave(OTHER);
    landed.land(editResult());
    await first;
    expect(await second).toBe(false);
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
    expect(session()).toMatchObject({ path: OTHER, notice: DROPPED });
  });

  it("waits for an edit still being applied", async () => {
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().checkingSave).toBe(true));
    await new Promise((resolve) => setTimeout(resolve));
    expect(asked).toEqual([]);
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();

    landed.land(editResult());
    await Promise.all([editing, restoring]);
    expect(mockedIpc.restoreBackup).toHaveBeenCalledOnce();
    expect(session().dirty).toBe(false);
    expect(useEditorStore.getState().history).toEqual({ undo: [], redo: [] });
  });

  it("says the edit still being applied is lost, where nothing was unsaved before it", async () => {
    useFileSessionStore.setState({ dirty: false });
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const restoring = screen().restore(BACKUP);
    landed.land(editResult());
    await Promise.all([editing, restoring]);
    expect(question()).toContain("Your unsaved changes to this file are lost.");
    expect(mockedIpc.restoreBackup.mock.calls[0][2]).toBe(true);
  });

  it("is not tried when an edit lands while the question is up", async () => {
    answers.saveAnyway = null;
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
    await edit();
    expect(session().saveAnywayPrompt).toBeNull();
    await restoring;
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
  });

  it("is not tried once another document was opened while it waited for an edit", async () => {
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().checkingSave).toBe(true));
    useIssuesStore.getState().load([]);
    landed.land(editResult());
    await Promise.all([editing, restoring]);
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    expect(session().saving).toBe(false);
  });

  it("ignores the watcher while it writes", async () => {
    const written = later<{ written: boolean; opened: OpenResult }>();
    mockedIpc.restoreBackup.mockReturnValueOnce(written.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(mockedIpc.restoreBackup).toHaveBeenCalled());
    await session().noteDiskChange({ path: OPEN_RESULT.path, change: "changed", dirty: false });
    expect(session().diskChange).toBeNull();
    written.land({ written: true, opened: RESTORED });
    await restoring;
    expect(session().diskChange).toBeNull();
  });
});

describe("Open a copy", () => {
  beforeEach(async () => {
    await screen().showBackups(FILE);
    mockedIpc.openBackupCopy.mockResolvedValue({ ...OPEN_RESULT, path: null });
  });

  it("opens the backup of the shown file and puts the screen away", async () => {
    await session().openSave(OPEN_RESULT.path);
    useLayoutStore.getState().showOpenDialog();
    await screen().openCopy(BACKUP);

    expect(mockedIpc.openBackupCopy).toHaveBeenCalledExactlyOnceWith(FILE, BACKUP.path);
    expect(session().copy).toEqual({ file: FILE, backup: BACKUP });
    expect(useLayoutStore.getState().openDialog).toBe(false);
    expect(screen().busy).toBeNull();
  });

  it("leaves the screen as it was when the player keeps their unsaved changes", async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    useLayoutStore.getState().showOpenDialog();
    questions.mockReturnValueOnce(null);
    await screen().openCopy(BACKUP);

    expect(mockedIpc.openBackupCopy).not.toHaveBeenCalled();
    expect(useLayoutStore.getState().openDialog).toBe(true);
    expect(screen()).toMatchObject({ busy: null, backups: { note: null } });
  });

  it("waits while the backup is being renamed, and while another document opens", async () => {
    const renamed = later<string>();
    mockedIpc.keepBackup.mockReturnValueOnce(renamed.promise);
    const keeping = screen().keep(BACKUP, true);
    await screen().openCopy({ ...BACKUP, kept: true });
    renamed.land(`${BACKUP.path}-kept`);
    await keeping;

    const opened = later<OpenResult>();
    mockedIpc.openBackupCopy.mockReturnValueOnce(opened.promise);
    const opening = screen().openCopy(UNDO);
    await until(() => expect(mockedIpc.openBackupCopy).toHaveBeenCalled());
    await screen().openCopy(BACKUP);
    opened.land({ ...OPEN_RESULT, path: null });
    await opening;
    expect(mockedIpc.openBackupCopy).toHaveBeenCalledExactlyOnceWith(FILE, UNDO.path);
  });

  it("says why a damaged one did not open, and lists again once one is gone", async () => {
    await session().openSave(OPEN_RESULT.path);
    useLayoutStore.getState().showOpenDialog();
    mockedIpc.openBackupCopy.mockRejectedValueOnce({ kind: "io", message: detail("Damaged.") });
    await screen().openCopy(BACKUP);
    expect(screen().backups?.note).toEqual({ message: "Damaged.", refused: true });
    expect(session()).toMatchObject({ status: "ready", path: OPEN_RESULT.path, copy: null });
    expect(useLayoutStore.getState().openDialog).toBe(true);
    expect(screen().busy).toBeNull();

    mockedIpc.openBackupCopy.mockRejectedValueOnce({ kind: "not_found", message: detail("No.") });
    mockedIpc.listBackups.mockResolvedValue([]);
    await screen().openCopy(BACKUP);
    const message = "This backup is no longer there, so nothing was changed.";
    expect(screen().backups).toMatchObject({ rows: [], note: { message, refused: true } });
  });
});

describe("Never delete", () => {
  const KEPT = `${BACKUP.path}-kept`;
  const kept = () => screen().backups?.rows?.map((row) => [row.path, row.kept]);

  beforeEach(async () => {
    mockedIpc.listBackups.mockResolvedValue([UNDO, BACKUP]);
    await screen().showBackups(FILE);
  });

  it("ticks the box at once, then takes the backup's new name where it stands", async () => {
    const renamed = later<string>();
    mockedIpc.keepBackup.mockReturnValueOnce(renamed.promise);
    const listing = later<BackupRow[]>();
    mockedIpc.listBackups.mockReturnValueOnce(listing.promise);
    const keeping = screen().keep(BACKUP, true);
    expect(kept()).toEqual([
      [UNDO.path, false],
      [BACKUP.path, true],
    ]);
    await screen().keep(BACKUP, false);
    expect(mockedIpc.keepBackup).toHaveBeenCalledExactlyOnceWith(BACKUP.path, true);

    renamed.land(KEPT);
    await until(() => expect(kept()?.[1]).toEqual([KEPT, true]));
    expect(screen().backups?.rows?.[1].file_name).toBe(`${BACKUP.file_name}-kept`);
    const listed = { ...BACKUP, path: KEPT, kept: true };
    listing.land([UNDO, listed]);
    await keeping;
    expect(screen().backups).toMatchObject({ rows: [UNDO, listed], note: null });

    mockedIpc.keepBackup.mockResolvedValueOnce(BACKUP.path);
    await screen().keep(listed, false);
    expect(mockedIpc.keepBackup).toHaveBeenLastCalledWith(KEPT, false);
  });

  it("unticks the box and says why when the backup could not be renamed", async () => {
    mockedIpc.keepBackup.mockRejectedValueOnce({ kind: "io", message: detail("Taken.") });
    await screen().keep(BACKUP, true);
    expect(kept()?.[1]).toEqual([BACKUP.path, false]);
    expect(screen().backups?.note).toEqual({ message: "Taken.", refused: true });

    mockedIpc.keepBackup.mockResolvedValueOnce(KEPT);
    await screen().keep(BACKUP, true);
    expect(screen().backups?.note).toBeNull();
  });

  it("lists again once the backup turns out to be gone", async () => {
    const why = detail("The system cannot find the file specified. (os error 2)");
    mockedIpc.keepBackup.mockRejectedValueOnce({ kind: "not_found", message: why });
    mockedIpc.listBackups.mockResolvedValue([UNDO]);
    await screen().keep(BACKUP, true);

    const message = "This backup is no longer there, so nothing was changed.";
    expect(screen().backups).toMatchObject({ rows: [UNDO], note: { message, refused: true } });
  });

  it("says nothing over another file's backups", async () => {
    const renamed = later<string>();
    mockedIpc.keepBackup.mockReturnValueOnce(renamed.promise);
    const keeping = screen().keep(BACKUP, true);
    await screen().showBackups(OTHER);
    renamed.land(KEPT);
    await keeping;
    expect(screen().backups).toMatchObject({ path: OTHER, rows: [UNDO, BACKUP], note: null });
  });

  it("puts nothing back while the backup is being renamed", async () => {
    const renamed = later<string>();
    mockedIpc.keepBackup.mockReturnValueOnce(renamed.promise);
    const keeping = screen().keep(BACKUP, true);
    await screen().restore({ ...BACKUP, kept: true });
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    renamed.land(KEPT);
    await keeping;
  });

  it("does nothing while a file is being written", async () => {
    useFileSessionStore.setState({ saving: true });
    await screen().keep(BACKUP, true);
    expect(mockedIpc.keepBackup).not.toHaveBeenCalled();
    useFileSessionStore.setState({ saving: false });
  });

  it("does nothing while a restore is asking", async () => {
    answers.saveAnyway = null;
    const restoring = screen().restore(BACKUP);
    await until(() => expect(session().saveAnywayPrompt).not.toBeNull());
    await screen().keep(BACKUP, true);
    expect(mockedIpc.keepBackup).not.toHaveBeenCalled();
    session().answerSaveAnyway(false);
    await restoring;
  });
});

describe("File > Backups…", () => {
  it("shows the Open screen on the open file, with the details over a narrow list", async () => {
    await session().openSave(OPEN_RESULT.path);
    useRecentsStore.setState({ recents: [] });
    screen().setFilter("zzz");
    showFileBackups();

    expect(useLayoutStore.getState().openDialog).toBe(true);
    expect(useRecentsStore.getState().recents.map((r) => r.path)).toEqual([OPEN_RESULT.path]);
    expect(screen()).toMatchObject({
      tab: "recent",
      filter: "",
      selected: recentKey(OPEN_RESULT.path),
      sheet: true,
    });
  });

  it("asks for the backups of that file alone, until they are read", async () => {
    await session().openSave(OPEN_RESULT.path);
    mockedIpc.listBackups.mockResolvedValue([]);
    showFileBackups();
    await screen().showBackups(OPEN_RESULT.path);
    expect(screen().backups).toMatchObject({ rows: [], wanted: true });

    mockedIpc.listBackups.mockResolvedValue([BACKUP]);
    await screen().showBackups(OTHER);
    expect(screen().backups).toMatchObject({ rows: [BACKUP], wanted: false });
    expect(screen().backupsWanted).toBeNull();
  });

  it("keeps the open file listed when it was deleted, so a backup can put it back", async () => {
    await session().openSave(OPEN_RESULT.path);
    mockedIpc.missingPaths.mockResolvedValue([OPEN_RESULT.path]);
    await screen().load();
    expect(useRecentsStore.getState().recents.map((r) => r.path)).toEqual([OPEN_RESULT.path]);
  });

  it("does nothing for a document that was never saved, or a copy of a backup", async () => {
    showFileBackups();
    mockedIpc.openBackupCopy.mockResolvedValue({ ...OPEN_RESULT, path: null });
    await session().openCopy(FILE, BACKUP);
    showFileBackups();
    expect(useLayoutStore.getState().openDialog).toBe(false);
  });
});
