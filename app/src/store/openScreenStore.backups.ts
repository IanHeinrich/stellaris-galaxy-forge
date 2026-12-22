import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { BackupRow } from "../generated/BackupRow";
import { restoreBackup, type RestoreNote } from "./fileSessionStore.restore";
import type { OpenScreenState } from "./openScreenStore";

/** The backups of the file the details pane shows. */
export interface ShownBackups {
  path: string;
  /** Newest first; null until they are read. */
  rows: BackupRow[] | null;
  /** How the last restore of the file ended, until another file is shown. */
  note: RestoreNote | null;
  /** File → Backups… asked for them, so they come into view and an empty list says so. */
  wanted: boolean;
}

type BackupActions = Pick<OpenScreenState, "showBackups" | "rereadBackups" | "restore">;

/** Listing a file's backups and putting one back; `rereadLists` reads what the screen lists again. */
export function backupActions(
  { getState: get, setState: set }: Pick<StoreApi<OpenScreenState>, "getState" | "setState">,
  rereadLists: () => Promise<void>,
): BackupActions {
  /** Counts the reads, so the answer of any but the last is dropped. */
  let reads = 0;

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
      if (shown === null) return;
      const note = await restoreBackup(shown.path, backup);
      if (note === null) return;
      const { backups } = get();
      if (backups?.path === shown.path) set({ backups: { ...backups, note } });
      await Promise.all([rereadLists(), get().rereadBackups()]);
    },
  };
}
