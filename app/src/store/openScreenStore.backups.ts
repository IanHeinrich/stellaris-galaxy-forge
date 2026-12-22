import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { BackupRow } from "../generated/BackupRow";
import { t } from "../lib/i18n";
import { fileName } from "../lib/paths";
import { useFileSessionStore } from "./fileSessionStore";
import { refusal, restoreBackup, type RestoreNote } from "./fileSessionStore.restore";
import { savesHeld } from "./fileSessionStore.saveGate";
import { useLayoutStore } from "./layoutStore";
import type { OpenScreenState } from "./openScreenStore";

/** The backups of the file the details pane shows. */
export interface ShownBackups {
  path: string;
  /** Newest first; null until they are read. */
  rows: BackupRow[] | null;
  /** How the last restore of the file ended, or why a backup could not be opened or kept, until another file is shown. */
  note: RestoreNote | null;
  /** File → Backups… asked for them, so they come into view and an empty list says so. */
  wanted: boolean;
}

type BackupActions = Pick<
  OpenScreenState,
  "showBackups" | "rereadBackups" | "restore" | "openCopy" | "keep"
>;

/**
 * Listing a file's backups, putting one back, opening a copy of one and keeping one from being
 * deleted; `rereadLists` reads what the screen lists again.
 */
export function backupActions(
  { getState: get, setState: set }: Pick<StoreApi<OpenScreenState>, "getState" | "setState">,
  rereadLists: () => Promise<void>,
): BackupActions {
  /** Counts the reads, so the answer of any but the last is dropped. */
  let reads = 0;
  /** The paths of the backups being renamed, none of which is renamed again, restored or opened until it is. */
  const renaming = new Set<string>();

  /** Changes the row of the backup at `path` in its place. */
  function setRow(path: string, change: Partial<BackupRow>): void {
    const { backups } = get();
    if (backups === null || backups.rows === null) return;
    const rows = backups.rows.map((row) => (row.path === path ? { ...row, ...change } : row));
    set({ backups: { ...backups, rows } });
  }

  return {
    async showBackups(path) {
      const { backups, backupsWanted } = get();
      if (path !== null && backups?.path === path) return;
      const wanted = path === backupsWanted;
      set({
        backups: path === null ? null : { path, rows: null, note: null, wanted },
        backupsWanted: null,
      });
      await get().rereadBackups();
    },

    async rereadBackups() {
      const mine = ++reads;
      const shown = get().backups;
      if (shown === null) return;
      const rows = await ipc.listBackups(shown.path).catch(() => shown.rows);
      const { backups } = get();
      if (mine === reads && backups !== null) set({ backups: { ...backups, rows } });
    },

    async restore(backup) {
      const shown = get().backups;
      if (shown === null || renaming.has(backup.path)) return;
      const note = await restoreBackup(shown.path, backup);
      if (note === null) return;
      const { backups } = get();
      if (backups?.path === shown.path) set({ backups: { ...backups, note } });
      await Promise.all([rereadLists(), get().rereadBackups()]);
    },

    async openCopy(backup) {
      const { backups: shown, busy } = get();
      if (shown === null || busy !== null || renaming.has(backup.path)) return;
      set({ busy: shown.path, rowError: null });
      const session = useFileSessionStore;
      const outcome = await session
        .getState()
        .openCopy(shown.path, backup)
        .finally(() => set({ busy: null }));
      if (outcome === "cancelled") return;
      if (outcome === "opened") {
        useLayoutStore.getState().hideOpenDialog();
        return;
      }
      const { error, errorKind } = session.getState();
      const message =
        errorKind === "not_found"
          ? t("status.restore.gone")
          : (error ?? t("status.open.another_opening"));
      const { backups } = get();
      if (backups?.path === shown.path) {
        set({ backups: { ...backups, note: { message, refused: true } } });
      }
      await get().rereadBackups();
    },

    async keep({ path }, keep) {
      const shown = get().backups;
      const session = useFileSessionStore.getState();
      if (shown === null || session.saving || savesHeld(session) || renaming.has(path)) return;
      renaming.add(path);
      setRow(path, { kept: keep });
      let refused: RestoreNote | null = null;
      try {
        const renamed = await ipc.keepBackup(path, keep);
        setRow(path, { path: renamed, file_name: fileName(renamed), kept: keep });
      } catch (e) {
        setRow(path, { kept: !keep });
        refused = refusal(e);
      } finally {
        renaming.delete(path);
      }
      const { backups } = get();
      if (backups?.path === shown.path && (refused !== null || backups.note?.refused)) {
        set({ backups: { ...backups, note: refused } });
      }
      await get().rereadBackups();
    },
  };
}
