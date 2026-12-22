import { confirm } from "@tauri-apps/plugin-dialog";
import { isSgfError } from "../api/errors";
import * as ipc from "../api/ipc";
import type { BackupRow } from "../generated/BackupRow";
import { t } from "../lib/i18n";
import { backupMeta } from "../lib/openRows";
import { fileName, samePath } from "../lib/paths";
import { CLOUD_TITLE } from "../lib/sessionCopy";
import { formatDayTime } from "../lib/text";
import { useFileSessionStore, type FileSessionState } from "./fileSessionStore";
import { keepView } from "./fileSessionStore.refresh";
import { checkSave } from "./fileSessionStore.saveGate";
import { whileSaving } from "./fileSessionStore.writes";
import { recentSubtitle, useRecentsStore } from "./recentsStore";

/** How a restore the player agreed to ended, in a sentence. */
export interface RestoreNote {
  message: string;
  /** The backup was refused, or writing it failed. */
  refused: boolean;
}

/**
 * Puts `backup` back as the file at `path` once the player agrees. The open document follows
 * when that file is its own, its view kept; any other is left alone. Resolves null when nothing
 * was tried: the player cancelled, or a save, an open or another restore was under way.
 */
export async function restoreBackup(path: string, backup: BackupRow): Promise<RestoreNote | null> {
  const session = useFileSessionStore;
  if (writing(session.getState()) || session.getState().checkingSave) return null;
  const { status, dirty, path: open } = session.getState();
  const discard = status === "ready" && dirty && open !== null && samePath(open, path);
  const agreed = await checkSave(session, () => confirmRestore(path, backup, discard));
  if (!agreed || writing(session.getState())) return null;
  const file = fileName(path);
  const meta = backupMeta(backup);
  try {
    const written = await whileSaving(session, async () => {
      const restored = await ipc.restoreBackup(path, backup.path, discard);
      // Another document may have started opening meanwhile, and it is the one to show.
      const now = session.getState();
      if (restored.opened !== null && now.status === "ready" && now.path === open) {
        keepView(session, restored.opened);
        session.setState({ lastSave: null, savedAt: null, pausedSave: null, notice: null });
      }
      return restored.written;
    });
    if (meta !== null) useRecentsStore.getState().restate(path, recentSubtitle("save", meta));
    const message = written
      ? t("status.restore.done", { file, when: replacedAt(backup) })
      : t("status.restore.matches", { file });
    return { message, refused: false };
  } catch (e) {
    const gone = isSgfError(e) && e.kind === "not_found";
    return { message: gone ? t("status.restore.gone") : ipc.errorMessage(e), refused: true };
  }
}

/** When `backup` stopped being the file: "today, 14:51". */
export function replacedAt(backup: Pick<BackupRow, "replaced">): string {
  return formatDayTime(new Date(backup.replaced));
}

function writing({ status, saving }: FileSessionState): boolean {
  return saving || status === "loading";
}

/** Asks before a restore, saying what goes back, what is lost, and what else can write the file. */
async function confirmRestore(path: string, backup: BackupRow, discard: boolean): Promise<boolean> {
  const [missing, pid, cloud] = await Promise.all([
    ipc.missingPaths([path]).catch(() => []),
    backupMeta(backup) !== null ? ipc.stellarisPid().catch(() => null) : null,
    ipc.isCloudSave(path).catch(() => false),
  ]);
  const lines = [
    t("status.restore.question", { file: fileName(path), when: replacedAt(backup) }),
    ...(missing.length === 0 ? [t("status.restore.keeps_current")] : []),
    ...(discard ? [t("status.restore.loses_edits")] : []),
    ...(pid !== null ? [t("status.restore.game_running")] : []),
    ...(cloud ? [t(CLOUD_TITLE)] : []),
  ];
  return askRestore(t("status.restore.title"), lines.join("\n\n"));
}

/** Shows `text` under `title`, offering Restore and Cancel; resolves true for Restore. */
function askRestore(title: string, text: string): Promise<boolean> {
  return confirm(text, {
    title,
    kind: "warning",
    okLabel: t("status.restore.ok"),
    cancelLabel: t("status.restore.cancel"),
  });
}
