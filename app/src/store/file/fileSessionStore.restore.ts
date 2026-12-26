import { isSgfError } from "../../api/errors";
import * as ipc from "../../api/ipc";
import type { BackupRow } from "../../generated/BackupRow";
import { replacedAt } from "../../lib/backups";
import { t, type MessageKey } from "../../lib/i18n/index";
import { backupMeta } from "../../lib/openRows";
import { fileName, samePath } from "../../lib/paths";
import { CLOUD_TITLE } from "../../lib/sessionCopy";
import { dropWaitingEdits } from "../editor/editorEdits";
import { enqueue } from "../editor/editQueue";
import { forgetFailedOpen, useFileSessionStore, type FileSessionState } from "../fileSessionStore";
import { keepView } from "./fileSessionStore.refresh";
import {
  askSaveAnyway,
  checkSave,
  documentLoading,
  savesHeld,
  type SessionApi,
} from "./fileSessionStore.saveGate";
import { whileSaving } from "./fileSessionStore.writes";
import { issuesDocument } from "../issuesStore";
import { useLayoutStore } from "../app/layoutStore";
import { recentText, useRecentsStore } from "./recentsStore";

/** How a restore the player agreed to ended, or why a backup could not be kept, in a sentence. */
export interface RestoreNote {
  message: string;
  /** The backup was refused, or writing or renaming it failed. */
  refused: boolean;
}

/**
 * Puts `backup` back as the file at `path` once the player agrees. The open document follows
 * when that file is its own, its view kept; any other is left alone. It runs in the edit queue,
 * so an edit asked for before it is made to the document it replaces, and one asked for during it
 * is dropped. The open file is left first, as anything that replaces the document leaves it.
 * Resolves null when nothing was tried: the player cancelled, a save, an open or another restore
 * was under way, or the save on the way out didn't land.
 */
export async function restoreBackup(path: string, backup: BackupRow): Promise<RestoreNote | null> {
  const session = useFileSessionStore;
  if (writing(session.getState()) || savesHeld(session.getState())) return null;
  const agreed = await checkSave(session, () => confirmRestore(session, path, backup));
  if (!agreed || writing(session.getState())) return null;
  const file = fileName(path);
  const meta = backupMeta(backup);
  const mine = issuesDocument();
  const isOwn = ({ status, path: open }: FileSessionState) =>
    status === "ready" && open !== null && samePath(open, path);
  const put = async () => {
    const { path: open, dirty } = session.getState();
    if (mine !== issuesDocument() || documentLoading(session.getState())) return null;
    const discard = isOwn(session.getState()) && dirty;
    const answer = await ipc.restoreBackup(path, backup.path, discard);
    // Another document may have started opening meanwhile, and it is the one to show.
    const now = session.getState();
    if (answer.opened !== null && now.status === "ready" && now.path === open) {
      dropWaitingEdits();
      keepView(session, answer.opened);
      session.setState({ lastSave: null, savedAt: null, pausedSave: null, notice: null });
    }
    return answer;
  };
  const go = () => enqueue(() => whileSaving(session, put));
  try {
    const restored = isOwn(session.getState()) ? await leaveFor(backup, go) : await go();
    if (restored === null) return null;
    const { written, opened } = restored;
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

/** Leaves the open document for `go`, a save on the way there leaving `backup` in place; null when it stays. */
async function leaveFor<T>(backup: BackupRow, go: () => Promise<T>): Promise<T | null> {
  const { getState, setState } = useFileSessionStore;
  setState({ wantedBackup: backup.path });
  try {
    return (await getState().leave(go))?.left ?? null;
  } finally {
    setState({ wantedBackup: null });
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

/**
 * Asks before a restore, saying what goes back, what else can write the file, and which checks for
 * these failed.
 */
async function confirmRestore(
  session: SessionApi,
  path: string,
  backup: BackupRow,
): Promise<boolean> {
  const [missing, pid, cloud] = await Promise.all([
    ipc.missingPaths([path]).catch(() => null),
    backupMeta(backup) !== null ? ipc.stellarisPid().catch(() => undefined) : null,
    ipc.isCloudSave(path).catch(() => null),
  ]);
  const more: MessageKey[] = [
    ...(missing === null ? (["status.restore.missing_unchecked"] as const) : []),
    ...(missing?.length === 0 ? (["status.restore.keeps_current"] as const) : []),
    ...(pid === undefined ? (["status.restore.game_unchecked"] as const) : []),
    ...(typeof pid === "number" ? (["status.restore.game_running"] as const) : []),
    ...(cloud === null ? (["status.restore.cloud_unchecked"] as const) : []),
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
