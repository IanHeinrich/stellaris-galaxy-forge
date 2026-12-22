import type { BackupRow } from "../generated/BackupRow";
import { t } from "./i18n";
import { fileName, restoredPath } from "./paths";
import { formatDayTime } from "./text";

/** A backup open as a document with no file of its own. */
export interface BackupCopy {
  /** The path of the file it is a backup of. */
  file: string;
  /** The backup as it was listed; it may have been renamed or deleted since. */
  backup: BackupRow;
}

/** What names the open document. */
interface NamedDocument {
  path: string | null;
  title: string | null;
  copy: BackupCopy | null;
}

/** When `backup` stopped being the file: "today, 14:51". */
export function replacedAt(backup: Pick<BackupRow, "replaced">): string {
  return formatDayTime(new Date(backup.replaced));
}

/** The open document's name: its file's, the file and version of a copy, or its own title. */
export function documentName({ path, title, copy }: NamedDocument): string {
  if (path !== null) return fileName(path);
  if (copy === null) return title ?? "";
  return t("status.copy.name", { file: fileName(copy.file), when: replacedAt(copy.backup) });
}

/** The document's file, or where a copy of a backup is offered to be saved; null for a new one. */
export function savePath({ path, copy }: Pick<NamedDocument, "path" | "copy">): string | null {
  return path ?? (copy === null ? null : restoredPath(copy.file));
}
