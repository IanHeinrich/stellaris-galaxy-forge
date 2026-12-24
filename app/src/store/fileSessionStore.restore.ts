import { isSgfError } from "../api/errors";
import * as ipc from "../api/ipc";
import type { BackupRow } from "../generated/BackupRow";
import { replacedAt } from "../lib/backups";
import { t, type MessageKey } from "../lib/i18n";
import { backupMeta } from "../lib/openRows";
import { fileName, samePath } from "../lib/paths";
import { CLOUD_TITLE } from "../lib/sessionCopy";
import { forgetFailedOpen, useFileSessionStore, type FileSessionState } from "./fileSessionStore";
import { keepView } from "./fileSessionStore.refresh";
import {
  askSaveAnyway,
  checkSave,
  documentLoading,
  savesHeld,
  type SessionApi,
} from "./fileSessionStore.saveGate";
import { whileSaving } from "./fileSessionStore.writes";
import { useLayoutStore } from "./layoutStore";
import { recentText, useRecentsStore } from "./recentsStore";

/** How a restore the player agreed to ended, or why a backup could not be kept, in a sentence. */
export interface RestoreNote {
  message: string;
  /** The backup was refused, or writing or renaming it failed. */
  refused: boolean;
}

/**
 * Puts `backup` back as the file at `path` once the player agrees. The open document follows
 * when that file is its own, its view kept; any other is left alone. Resolves null when nothing
 * was tried: the player cancelled, or a save, an open or another restore was under way.
 */
export async function restoreBackup(path: string, backup: BackupRow): Promise<RestoreNote | null> {
  const session = useFileSessionStore;
  if (writing(session.getState()) || savesHeld(session.getState())) return null;
  const { status, dirty, path: open } = session.getState();
  const discard = status === "ready" && dirty && open !== null && samePath(open, path);
  const agreed = await checkSave(session, () => confirmRestore(session, path, backup, discard));
  if (!agreed || writing(session.getState())) return null;
  const file = fileName(path);
  const meta = backupMeta(backup);
  try {
    const { written, opened } = await whileSaving(session, async () => {
      const restored = await ipc.restoreBackup(path, backup.path, discard);
      // Another document may have started opening meanwhile, and it is the one to show.
      const now = session.getState();
      if (restored.opened !== null && now.status === "ready" && now.path === open) {
        keepView(session, restored.opened);
        session.setState({ lastSave: null, savedAt: null, pausedSave: null, notice: null });
      }
      return restored;
    });
    if (written) forgetFailedOpen(path);
    const { restate } = useRecentsStore.getState();
    if (opened !== null) {
      const { kind, title, galaxy } = opened;
      restate(opened.path ?? path, recentText(kind, title, opened.meta, galaxy.systems.length));
    } else if (meta !== null) {
      restate(path, recentText("save", meta.name, meta));
    }
    const message = written
      ? t("status.restore.done", { file, when: replacedAt(backup) })
      : t("status.restore.matches", { file });
    return { message, refused: false };
  } catch (e) {
    return refusal(e);
  }
}

/**
 * Puts the backup the open copy was read from back as its file once the player agrees, then
 * opens that file; does nothing once the copy has edits, which restoring would leave behind.
 */
export async function restoreCopy(): Promise<void> {
  const { getState, setState } = useFileSessionStore;
  const { copy, dirty } = getState();
  if (copy === null || dirty) return;
  const note = await restoreBackup(copy.file, copy.backup);
  if (note === null) return;
  if (note.refused) {
    setState({ error: t("status.restore.copy_stays", { why: note.message }), errorKind: null });
    return;
  }
  if (getState().copy === copy && (await getState().openScenario(copy.file))) {
    useLayoutStore.getState().hideOpenDialog();
  }
  if (getState().status === "ready") setState({ notice: note.message });
}

/** What to say of `e`, which stopped a backup being restored or renamed. */
export function refusal(e: unknown): RestoreNote {
  const gone = isSgfError(e) && e.kind === "not_found";
  return { message: gone ? t("status.restore.gone") : ipc.errorMessage(e), refused: true };
}

function writing(state: FileSessionState): boolean {
  return state.saving || documentLoading(state);
}

/** Asks before a restore, saying what goes back, what is lost, and what else can write the file. */
async function confirmRestore(
  session: SessionApi,
  path: string,
  backup: BackupRow,
  discard: boolean,
): Promise<boolean> {
  const [missing, pid, cloud] = await Promise.all([
    ipc.missingPaths([path]).catch(() => []),
    backupMeta(backup) !== null ? ipc.stellarisPid().catch(() => null) : null,
    ipc.isCloudSave(path).catch(() => false),
  ]);
  const more: MessageKey[] = [
    ...(missing.length === 0 ? (["status.restore.keeps_current"] as const) : []),
    ...(discard ? (["status.restore.loses_edits"] as const) : []),
    ...(pid !== null ? (["status.restore.game_running"] as const) : []),
    ...(cloud ? [CLOUD_TITLE] : []),
  ];
  return askSaveAnyway(session, {
    title: "status.restore.title",
    question: "status.restore.question",
    more,
    args: { file: fileName(path), when: replacedAt(backup) },
    ok: "status.restore.ok",
  });
}
