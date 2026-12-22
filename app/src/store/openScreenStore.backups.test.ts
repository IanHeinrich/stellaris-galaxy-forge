import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { BackupRow } from "../generated/BackupRow";
import type { OpenResult } from "../generated/OpenResult";
import { recentKey } from "../lib/openRows";
import { backupRow, campaignSave, detail, saveMeta, TERRAN } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { useEditorStore } from "./editorStore";
import { OPEN_RESULT, saveResult } from "./fixture";
import { useGalaxyStore } from "./galaxyStore";
import { useLayoutStore } from "./layoutStore";
import { showFileBackups } from "./openScreenStore";
import { listed, screen } from "./openScreenStore.fixture";
import { useRecentsStore } from "./recentsStore";
import { edit, listen, resetSession, session } from "./sessionFixture";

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

/** What the confirmation asked, as one text. */
const asked = () => String(mockedIpc.confirm.mock.calls[0][0]);

/** An answer a test lands when it is ready to. */
function later<T>(): { promise: Promise<T>; land(value: T): void } {
  let land: (value: T) => void = () => undefined;
  const promise = new Promise<T>((resolve) => (land = resolve));
  return { promise, land };
}

beforeEach(() => {
  resetSession();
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
    expect(screen().backups).toEqual({ path: OTHER, rows: [UNDO], note: null });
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
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await screen().restore(BACKUP);

    expect(mockedIpc.confirm).toHaveBeenCalledTimes(1);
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
    mockedIpc.confirm.mockClear();

    await screen().restore(BACKUP);
    expect(mockedIpc.confirm).not.toHaveBeenCalled();
    expect(mockedIpc.restoreBackup).not.toHaveBeenCalled();
    save.land(saveResult({ dirty: false }));
    await saving;
  });

  it("holds a save off while it asks and while it writes", async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    const answer = later<boolean>();
    mockedIpc.confirm.mockReturnValueOnce(answer.promise);
    const written = later<{ written: boolean; opened: null }>();
    mockedIpc.restoreBackup.mockReturnValueOnce(written.promise);
    const restoring = screen().restore(BACKUP);
    await until(() => expect(mockedIpc.confirm).toHaveBeenCalled());
    await session().save();
    answer.land(true);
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
    expect(screen().backups).toEqual({ path: FILE, rows: [], note: { message, refused: true } });
  });
});

describe("a restore", () => {
  it("says what it does, then lists the backups and the saves again", async () => {
    useRecentsStore.setState({
      recents: [{ kind: "save", path: FILE, title: "T", subtitle: "2300.01.01", openedAt: 1 }],
    });
    await screen().load();
    await screen().showBackups(FILE);
    mockedIpc.listBackups.mockResolvedValue([UNDO, BACKUP]);
    const older = campaignSave({ meta: saveMeta({ date: "2200.01.01" }) });
    mockedIpc.listCampaignSaves.mockResolvedValue([older]);
    await screen().restore(BACKUP);

    expect(asked()).toMatch(
      /^2206\.11\.16\.sav goes back to the version replaced .*2020.*\.\n\nThe file as it is now becomes a backup, so you can restore it again\.$/,
    );
    expect(mockedIpc.confirm.mock.calls[0][1]).toEqual({
      title: "Restore this backup?",
      kind: "warning",
      okLabel: "Restore",
      cancelLabel: "Cancel",
    });
    expect(mockedIpc.restoreBackup).toHaveBeenCalledExactlyOnceWith(FILE, BACKUP.path, false);
    expect(screen().backups?.rows).toEqual([UNDO, BACKUP]);
    expect(screen().backups?.note?.message).toMatch(
      /^Restored 2206\.11\.16\.sav to the version replaced .*\.$/,
    );
    expect(screen().files[TERRAN.dir]).toEqual([older]);
    expect(useRecentsStore.getState().recents[0].subtitle).toContain("2206.11.16");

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

    expect(asked()).toContain("Stellaris is running and can save over this file.");
    expect(asked()).toContain("In Steam's cloud folder:");
    expect(asked()).not.toContain("becomes a backup");
    expect(asked()).not.toContain("Save anyway?");
  });

  it("gives a scenario no warning of the game, which only reads it", async () => {
    await screen().showBackups("C:/mods/a/map/setup_scenarios/a.txt");
    mockedIpc.stellarisPid.mockResolvedValue(42);
    await screen().restore(backupRow([], { holds: { kind: "scenario" } }));
    expect(asked()).not.toContain("Stellaris is running");
  });

  it("leaves another open document and its edits alone", async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    const { galaxy } = useGalaxyStore.getState();
    await screen().showBackups(OTHER);
    await screen().restore(BACKUP);

    expect(asked()).not.toContain("unsaved changes");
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
    await screen().restore(BACKUP);

    expect(asked()).toContain("Your unsaved changes to this file are lost.");
    expect(mockedIpc.restoreBackup.mock.calls[0][2]).toBe(true);
    expect(session()).toMatchObject({ status: "ready", dirty: false, lastSave: null });
    expect(useGalaxyStore.getState().systems.has(3)).toBe(false);
    expect(useEditorStore.getState().selection).toEqual([2]);
    expect(useEditorStore.getState().history).toEqual({ undo: [], redo: [] });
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

  it("keeps the open file listed when it was deleted, so a backup can put it back", async () => {
    await session().openSave(OPEN_RESULT.path);
    mockedIpc.missingPaths.mockResolvedValue([OPEN_RESULT.path]);
    await screen().load();
    expect(useRecentsStore.getState().recents.map((r) => r.path)).toEqual([OPEN_RESULT.path]);
  });

  it("does nothing for a document that was never saved", () => {
    showFileBackups();
    expect(useLayoutStore.getState().openDialog).toBe(false);
  });
});
