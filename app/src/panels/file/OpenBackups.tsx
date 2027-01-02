import { useEffect, useRef, useState } from "react";
import type { BackupCause } from "../../generated/BackupCause";
import type { BackupMark } from "../../generated/BackupMark";
import type { BackupRecord } from "../../generated/BackupRecord";
import type { BackupRow } from "../../generated/BackupRow";
import { BACKUP_CAP } from "../../generated/constants";
import type { SaveMeta } from "../../generated/SaveMeta";
import { replacedAt } from "../../lib/backups";
import { t, type MessageKey } from "../../lib/i18n";
import { displayNameIn } from "../../lib/names";
import { backupMeta } from "../../lib/openRows";
import { formatSize } from "../../lib/text";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { savesHeld } from "../../store/file/fileSessionStore.saveGate";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { useOpenScreenStore } from "../../store/file/openScreenStore";
import { ChangeList } from "../ChangeList";
import { ToggleField } from "../EditField";
import { Twisty } from "../Twisty";
import { Block, Warning } from "./detailParts";
import { keepInView } from "./keepInView";

/**
 * The backups of the file at `path`, whose header is `meta`, newest first. A file without any
 * shows nothing, unless File → Backups… asked.
 */
export function OpenBackups({ path, meta }: { path: string; meta: SaveMeta | null }) {
  const t = useT();
  const backups = useOpenScreenStore((s) => s.backups);
  const top = useRef<HTMLDivElement>(null);
  const shown = backups !== null && backups.path === path ? backups : null;
  const rows = shown?.rows ?? [];
  const note = shown?.note ?? null;
  const reveal = shown !== null && shown.wanted && shown.rows !== null;

  // What came of a restore is said over the rows, which may be scrolled far below it.
  useEffect(() => {
    if (note === null || top.current === null) return;
    // scrollIntoView would scroll the screen behind the pane as well, and cut off the dialog's top.
    const pane = top.current.closest(".open-details");
    if (pane === null) return;
    const by = top.current.getBoundingClientRect().top - pane.getBoundingClientRect().top;
    if (by < 0) pane.scrollTop += by;
  }, [note]);

  // The details above may load after the backups and would push them out of view.
  useEffect(() => {
    const pane = top.current?.closest(".open-details");
    if (!reveal || !pane || top.current === null) return;
    return keepInView(pane, top.current);
  }, [reveal]);

  if (rows.length === 0 && note === null && !reveal) return null;
  return (
    <div ref={top}>
      <Block title={t("file.backups.title", { count: String(rows.length) })}>
        {rows.some(prunable) && (
          <p className="od-soft">{t("file.backups.never_delete_help", { cap: BACKUP_CAP })}</p>
        )}
        {note !== null &&
          (note.refused ? (
            <Warning>{note.message}</Warning>
          ) : (
            <p className="od-soft">{note.message}</p>
          ))}
        {rows.length === 0 && note === null && <p className="od-soft">{t("file.backups.none")}</p>}
        <ul className="od-backups">
          {rows.map((row, i) => (
            <Backup key={rowKey(rows, i)} row={row} meta={meta} />
          ))}
        </ul>
      </Block>
    </div>
  );
}

/** Whether saving could ever delete the backup, which it never does the marked one. */
function prunable(row: BackupRow): boolean {
  return row.mark === null;
}

/** What tells a backup from the others while its path changes, so its checkbox keeps the focus. */
function rowKey(rows: readonly BackupRow[], i: number): string {
  const name = (row: BackupRow) => row.file_name.replace(/-kept$/i, "");
  const own = name(rows[i]);
  // A copy made by hand can leave a backup under both names.
  const older = rows.slice(i + 1).filter((row) => name(row) === own);
  return `${own} ${older.length}`;
}

function Backup({ row, meta }: { row: BackupRow; meta: SaveMeta | null }) {
  const t = useT();
  const writing = useFileSessionStore((s) => s.saving || savesHeld(s));
  const restore = useOpenScreenStore((s) => s.restore);
  const openCopy = useOpenScreenStore((s) => s.openCopy);
  const keep = useOpenScreenStore((s) => s.keep);
  return (
    <li>
      <div className="od-replaced">
        <span title={row.file_name}>{t("file.backups.replaced", { when: replacedAt(row) })}</span>
        {row.mark !== null && <MarkBadge mark={row.mark} />}
      </div>
      <Holds row={row} meta={meta} />
      <Before record={row.record} />
      <div className="od-backup-actions">
        {row.holds.kind !== "unreadable" && (
          <>
            <button type="button" disabled={writing} onClick={() => void restore(row)}>
              {t("file.backups.restore")}
            </button>
            <button type="button" disabled={writing} onClick={() => void openCopy(row)}>
              {t("file.backups.open_copy")}
            </button>
          </>
        )}
        {(prunable(row) || row.kept) && (
          <ToggleField
            label={t("file.backups.never_delete")}
            checked={row.kept}
            disabledReason={writing ? t("file.backups.never_delete_waits") : undefined}
            onChange={(checked) => void keep(row, checked)}
          />
        )}
      </div>
    </li>
  );
}

const MARKS: Record<BackupMark, { label: MessageKey; title?: MessageKey }> = {
  original: { label: "file.backups.original" },
  earliest: { label: "file.backups.earliest", title: "file.backups.earliest_title" },
};

function MarkBadge({ mark }: { mark: BackupMark }) {
  const t = useT();
  const { label, title } = MARKS[mark];
  return (
    <span className="od-badge" title={title && t(title)}>
      {t(label)}
    </span>
  );
}

/** What the backup holds, its empire only when it is not the one of the file's own `meta`. */
function Holds({ row, meta }: { row: BackupRow; meta: SaveMeta | null }) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const held = backupMeta(row);
  const facts: string[] = [];
  if (row.holds.kind === "unreadable") facts.push(t("file.backups.unreadable"));
  if (held !== null) {
    if (meta !== null && held.name !== meta.name) facts.push(displayNameIn(names, held.name));
    facts.push(held.date);
  }
  facts.push(formatSize(row.size));
  return <div className="od-soft">{facts.filter(Boolean).join(" · ")}</div>;
}

/** What the save that replaced a backup did: why it wrote over the file, then its edits. */
function Before({ record }: { record: BackupRecord | null }) {
  const t = useT();
  const [all, setAll] = useState(false);
  const why = record === null ? null : reason(record.cause);
  const changes = record?.changes ?? [];
  const count = changes.length + (record?.more ?? 0);
  if (why === null && count === 0) {
    return <p className="od-soft od-unrecorded">{t("file.backups.not_recorded")}</p>;
  }
  const edits = changes.map((edit) => t("file.backups.edit", { edit })).join(" ");
  return (
    <>
      {why !== null && <p>{why}</p>}
      {count > 0 && <p className="od-before">{t("file.backups.before", { edits })}</p>}
      {count > 1 && (
        <button type="button" className="link" aria-expanded={all} onClick={() => setAll(!all)}>
          <Twisty open={all} />
          {t("file.backups.edits", { n: count })}
        </button>
      )}
      {all && (
        <ChangeList changes={changes.map((description, i) => ({ seq: i + 1, description }))} />
      )}
      {all && record !== null && record.more > 0 && (
        <p className="od-soft">{t("file.backups.more_edits", { n: record.more })}</p>
      )}
    </>
  );
}

/** Why a file was written over, when it was more than its own edits being saved. */
function reason(cause: BackupCause): string | null {
  switch (cause.kind) {
    case "edits":
      return null;
    case "save_as":
      return cause.from === null
        ? t("file.backups.saved_over_new")
        : t("file.backups.saved_over_from", { file: cause.from });
    case "overwrite":
      return t("file.backups.overwritten");
    case "restore":
      return t("file.backups.before_restore", { when: replacedAt(cause) });
  }
}
