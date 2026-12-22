/**
 * The backups beside a saved file. Command and argument names match
 * `app/src-tauri/src/commands/backup.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { BackupRow } from "../generated/BackupRow";
import type { OpenResult } from "../generated/OpenResult";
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

/**
 * Opens `backup`, one of the backups of the file at `path`, as a copy with no file of its own,
 * replacing the open document; emits `sgf://progress`.
 */
export function openBackupCopy(path: string, backup: string): Promise<OpenResult> {
  return invoke<OpenResult>("open_backup_copy", { path, backup });
}

/** Keeps `backup` whatever saving deletes, or lets it be deleted again; resolves the path it has from then on. */
export function keepBackup(backup: string, keep: boolean): Promise<string> {
  return invoke<string>("keep_backup", { backup, keep });
}
