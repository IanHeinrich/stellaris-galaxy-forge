/**
 * The backups beside a saved file. Command and argument names match
 * `app/src-tauri/src/commands/backup.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { BackupRow } from "../generated/BackupRow";
import type { Restored } from "../generated/Restored";

/** The backups of the file at `path`, newest first; none for a file never saved over. */
export function listBackups(path: string): Promise<BackupRow[]> {
  return invoke<BackupRow[]>("list_backups", { path });
}

/**
 * Put `backup` back as the file at `path`, which becomes a backup itself; emits `sgf://progress`.
 * When that file is the open document's, it is read again, and refused while the document has
 * unsaved changes unless `discard`.
 */
export function restoreBackup(path: string, backup: string, discard: boolean): Promise<Restored> {
  return invoke<Restored>("restore_backup", { path, backup, discard });
}
