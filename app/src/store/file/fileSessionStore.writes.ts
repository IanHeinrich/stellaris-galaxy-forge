import { save as saveDialog } from "@tauri-apps/plugin-dialog";
import { isSgfError } from "../../api/errors";
import { onProgress } from "../../api/events";
import * as ipc from "../../api/ipc";
import type { Issue } from "../../generated/Issue";
import type { SaveReply } from "../../generated/SaveReply";
import { savePath } from "../../lib/backups";
import { documentCapabilities } from "../../lib/capabilities";
import { DOCUMENT_KINDS, isPaintTarget } from "../../lib/documentKinds";
import { t } from "../../lib/i18n/index";
import { paintLayer, scenarioHeaderName } from "../../lib/scenario/paint";
import { copyPath, fileName, isUnder, joinPath, samePath } from "../../lib/paths";
import { editsSettled, enqueue } from "../editor/editQueue";
import type { FileSessionState } from "../fileSessionStore";
import {
  askChangedOnDisk,
  askUnchecked,
  checkSave,
  confirmCloudWrite,
  confirmCopy,
  confirmDisagreeingLinks,
  confirmEditCrashed,
  confirmGameRunning,
  confirmIssues,
  confirmTurnedOff,
  savesHeld,
  type SessionApi,
} from "./fileSessionStore.saveGate";
import { useGalaxyStore } from "../galaxyStore";
import { issuesDocument, useIssuesStore } from "../issuesStore";
import { documentMark } from "../questionStore";
import { paintScenariosDir, standingProfile, usePaintModStore } from "./paintModStore";
import { recentText, useRecentsStore } from "./recentsStore";

export const SAVE_FILTER = DOCUMENT_KINDS.save.fileFilter;
export const SCENARIO_FILTER = DOCUMENT_KINDS.scenario.fileFilter;

type WriteActions = Pick<
  FileSessionState,
  "save" | "saveAs" | "saveIntoPaintMod" | "exportScenario" | "refreshExport" | "confirmExport"
>;

/**
 * Everything that writes a file: the session's own, or an export beside it. `opens` counts the
 * documents opened, so a preview that lands after another one opened is dropped.
 */
export function writeActions(session: SessionApi, opens: () => number): WriteActions {
  const { getState: get, setState: set } = session;

  /**
   * Previews the export under the standing profile. `again` reads it once more for an export
   * already pending, and drops the answer if that export was answered meanwhile.
   */
  async function preview(again: boolean): Promise<void> {
    const { status, saving, pendingExport } = get();
    if (status !== "ready" || saving || !documentCapabilities(get()).export) return;
    if (again && pendingExport === null) return;
    const mine = opens();
    const profile = standingProfile();
    try {
      const report = await ipc.previewExport(profile);
      // A preview that lands after another document opened, after the profile changed, or after
      // the export it was read again for was answered, belongs to nobody.
      if (mine !== opens() || get().status !== "ready" || profile !== standingProfile()) return;
      if (again && get().pendingExport === null) return;
      set({ pendingExport: { report, profile } });
    } catch (e) {
      set({ error: ipc.errorMessage(e), errorKind: isSgfError(e) ? e.kind : null });
    }
  }

  /** Asks where the file goes, starting at `defaultPath`, and writes it there. */
  async function saveTo(
    defaultPath: string | undefined,
    filter: { name: string; extensions: string[] },
  ): Promise<void> {
    let picked: string | null = null;
    const saved = await writeOwnFile(session, async (asking) => {
      if (!(await confirmIssues(asking, () => saveTo(picked ?? defaultPath, filter)))) return null;
      if (!(await confirmTurnedOff(asking))) return null;
      picked ??= await pickPath(asking, defaultPath, filter);
      if (picked === null) return null;
      const chosen = picked;
      const { path } = get();
      const over = path !== null && samePath(chosen, path);
      if (over && !(await confirmEditCrashed(asking))) return null;
      if (!(await confirmGameRunning(asking))) return null;
      return (...terms) => ipc.saveAs(chosen, ...terms);
    });
    if (saved) noteSavedIntoPaintMod(session);
  }

  return {
    async save() {
      const { status, saving, changedOnDiskPrompt, path, cloud } = get();
      if (status !== "ready" || saving || savesHeld(get()) || changedOnDiskPrompt !== null) return;
      if (path === null) {
        await get().saveAs();
        return;
      }
      await writeOwnFile(session, async (asking) => {
        const ok =
          (await confirmIssues(asking, () => get().save())) &&
          (await confirmEditCrashed(asking)) &&
          (await confirmTurnedOff(asking)) &&
          (!cloud || (await confirmCloudWrite(asking, path))) &&
          (await confirmGameRunning(asking));
        return ok ? (...terms) => ipc.save(...terms) : null;
      });
    },

    async saveAs(defaultPath) {
      const { status, saving, changedOnDiskPrompt, kind, title } = get();
      if (status !== "ready" || saving || savesHeld(get()) || changedOnDiskPrompt !== null) return;
      const filter = DOCUMENT_KINDS[kind ?? "save"].fileFilter;
      const forPaintMod = paintLayer(get(), usePaintModStore.getState().paintMod);
      await saveTo(
        defaultPath ?? savePath(get()) ?? newFilePath(title, filter.extensions[0], forPaintMod),
        filter,
      );
    },

    async saveIntoPaintMod() {
      const dir = paintScenariosDir();
      const { kind, title } = get();
      if (!isPaintTarget(kind) || dir === null) return;
      const name = fileName(savePath(get())) || defaultName(title, "txt");
      await get().saveAs(name === undefined ? dir : joinPath(dir, name));
    },

    async exportScenario() {
      await preview(false);
    },

    async refreshExport() {
      await preview(true);
    },

    async confirmExport(profile) {
      const { pendingExport, status, saving, title } = get();
      if (pendingExport === null || status !== "ready" || saving) return;
      if (!documentCapabilities(get()).export) return;
      set({ pendingExport: null });
      if (profile === null) return;
      const picked = await saveDialog({
        defaultPath: newFilePath(title, "txt", profile === "paint_a_galaxy"),
        filters: [SCENARIO_FILTER],
      });
      if (picked === null) return;
      // The export is a second file: the session keeps its own path, and its edits stay unsaved.
      await runWrite(
        session,
        () => ipc.exportScenario(picked, profile),
        (result) => ({ lastExport: result, exportedAt: Date.now() }),
        writeFailed,
      );
    },
  };
}

/**
 * Asks where a file goes, starting at `defaultPath`, and again when Steam Cloud may overwrite it or
 * the check for that fails; null when the user cancelled either.
 */
async function pickPath(
  session: SessionApi,
  defaultPath: string | undefined,
  filter: { name: string; extensions: string[] },
): Promise<string | null> {
  const chosen = await saveDialog({ defaultPath, filters: [filter] });
  if (chosen === null) return null;
  const cloud = await ipc.isCloudSave(chosen).catch(() => null);
  if (cloud === null) {
    return (await askUnchecked(session, "status.check_failed.cloud_save")) ? chosen : null;
  }
  return !cloud || (await confirmCloudWrite(session, chosen)) ? chosen : null;
}

/** What a document with no file of its own is offered as a name. */
function defaultName(title: string | null, extension: string): string | undefined {
  return title === null ? undefined : `${title}.${extension}`;
}

/** Where a new file is offered: inside the mod's scenarios folder when it is written for the mod. */
function newFilePath(title: string | null, extension: string, forPaintMod: boolean) {
  const name = defaultName(title, extension);
  const dir = forPaintMod ? paintScenariosDir() : null;
  return dir !== null && name !== undefined ? joinPath(dir, name) : name;
}

/**
 * The "now what": once the file the session just wrote sits inside the mod's scenarios folder,
 * says how to find it in Stellaris. Silent when the header names no size yet.
 */
function noteSavedIntoPaintMod({ getState }: SessionApi): void {
  const { kind, path, setNotice } = getState();
  const dir = paintScenariosDir();
  if (!isPaintTarget(kind) || path === null || dir === null || !isUnder(path, dir)) return;
  const name = scenarioHeaderName(useGalaxyStore.getState().header);
  if (name === null) return;
  setNotice(t("status.paint_mod.saved_into", { size: name }));
}

/**
 * How a write that did not land ended: it failed with the error shown, or it was refused because
 * something else wrote the session's file since, which is left to the caller to ask about, or it
 * was never tried, since the document had changed by its turn.
 */
type WriteFailure = "failed" | "changed_on_disk" | "outdated";

/** Runs `write` with the session marked as saving, reporting its progress until it settles. */
export async function whileSaving<T>(
  { getState, setState }: SessionApi,
  write: () => Promise<T>,
): Promise<T> {
  setState({ saving: true });
  let unlisten: (() => void) | null = null;
  try {
    unlisten = await onProgress((progress) => {
      if (getState().saving) setState({ progress });
    });
    return await write();
  } finally {
    unlisten?.();
    setState({ saving: false, progress: null });
  }
}

/** Puts why a save didn't land on the session, where it stays until one does. */
function saveFailed(e: unknown): Partial<FileSessionState> {
  const saveError = t("status.save.failed", { why: ipc.errorMessage(e) });
  return { saveError, error: null, errorKind: null };
}

/** Puts why any other write didn't land on the session. */
function writeFailed(e: unknown): Partial<FileSessionState> {
  return { error: ipc.errorMessage(e), errorKind: isSgfError(e) ? e.kind : null };
}

/**
 * Runs `write` as `whileSaving` does, in the edit queue: the shell holds the document while it
 * writes, and an edit it answered first would be marked as saved. `settle` says what its result
 * changes, and `failed` what a failure does. Resolves the result once `write` answered, so a
 * caller can act on a save that actually happened. With `mark` it writes only the document as it
 * stood then.
 */
async function runWrite<T extends object>(
  session: SessionApi,
  write: () => Promise<T>,
  settle: (result: T) => Partial<FileSessionState>,
  failed: (e: unknown) => Partial<FileSessionState>,
  mark?: number,
): Promise<T | WriteFailure> {
  try {
    return await whileSaving(session, () =>
      enqueue(async (): Promise<T | WriteFailure> => {
        if (mark !== undefined && mark !== documentMark()) return "outdated";
        const result = await write();
        session.setState({ ...settle(result), error: null, errorKind: null });
        return result;
      }),
    );
  } catch (e) {
    if (isSgfError(e) && e.kind === "changed_on_disk") return "changed_on_disk";
    session.setState(failed(e));
    return "failed";
  }
}

/** What `ipc.save` takes after its own arguments: what the user agreed to, and a backup to leave. */
type SaveTerms = [force?: boolean, acceptMismatches?: boolean, spare?: string];

/** Asks what a save asks before it writes, and answers what writes it; null when it may not. */
type SaveCheck = (
  asking: SessionApi,
) => Promise<((...terms: SaveTerms) => Promise<SaveReply>) | null>;

/**
 * Writes the session to its own file once `check` has asked its questions, which start over
 * whenever an edit lands before the write does, without repeating what the user has agreed to.
 * When something else wrote that file since it was opened or last saved, the user can write over
 * it or pick another with Save As. Links the edits left disagreeing are written once the user
 * agrees; ones known to break the game never are, and the user can save a copy instead. Resolves
 * true once a write landed here.
 */
async function writeOwnFile(session: SessionApi, check: SaveCheck): Promise<boolean> {
  const asking: SessionApi = { ...session, agreed: new Set() };
  const { setLinks } = useIssuesStore.getState();
  const copy: CopyPath = { picked: null };
  const mine = issuesDocument();
  let force = false;
  /** The document whose disagreeing links the user agreed to. */
  let accepted: number | null = null;
  while (mine === issuesDocument()) {
    let mark = documentMark();
    const write = await checkSave(session, () => {
      mark = documentMark();
      return check(asking);
    });
    if (write === null) return false;
    const accept = accepted === mark;
    const { wantedBackup } = session.getState();
    const reply = await writeSave(session, mark, () =>
      write(...saveTerms(force, accept, wantedBackup)),
    );
    if (reply === "failed") return false;
    if (reply === "outdated") continue;
    if (reply !== "changed_on_disk" && reply.outcome === "saved") {
      if (!accept) setLinks([]);
      return true;
    }
    // An edit asked for during the write lands now, and what the answer says is not about it.
    await editsSettled();
    if (mark !== documentMark()) continue;
    if (reply === "changed_on_disk") {
      const answer = await askChangedOnDisk(session);
      if (answer === "save_as") await session.getState().saveAs();
      if (answer !== "overwrite") return false;
      force = true;
      continue;
    }
    setLinks(reply.findings);
    if (reply.outcome === "links_broken") {
      if ((await offerCopy(asking, reply.findings, copy, mark)) === "outdated") continue;
      return false;
    }
    if (!(await checkSave(session, () => confirmDisagreeingLinks(asking, reply.findings)))) {
      return false;
    }
    accepted = mark;
  }
  return false;
}

function saveTerms(force: boolean, accept: boolean, spare: string | null): SaveTerms {
  if (spare !== null) return [force, accept, spare];
  if (accept) return [force, true];
  return force ? [true] : [];
}

/** Lists the open document's file in Recent as just opened, or the file that didn't open. */
export function noteOpenInRecents({ getState }: SessionApi): void {
  const { path, kind, title, meta, failedOpen } = getState();
  if (path === null) return;
  if (failedOpen !== null) {
    const text = recentText(failedOpen.kind, fileName(path), null);
    useRecentsStore.getState().noteOpened({ kind: failedOpen.kind, path, ...text });
    return;
  }
  if (kind === null) return;
  const { systems } = useGalaxyStore.getState();
  useRecentsStore
    .getState()
    .noteOpened({ kind, path, ...recentText(kind, title ?? "", meta, systems.size) });
}

/**
 * Writes the session to its own file: where it lands becomes the session's path, listed in Recent
 * when it is another one, and a copy of a backup is a document like any other from then on.
 */
async function writeSave(
  session: SessionApi,
  mark: number,
  write: () => Promise<SaveReply>,
): Promise<SaveReply | WriteFailure> {
  const before = session.getState().path;
  const reply = await runWrite(
    session,
    write,
    (reply) =>
      reply.outcome === "saved"
        ? {
            lastSave: reply,
            path: reply.path,
            copy: null,
            cloud: reply.cloud,
            dirty: reply.dirty,
            savedAt: Date.now(),
            pausedSave: null,
            saveError: null,
          }
        : {},
    saveFailed,
    mark,
  );
  if (session.getState().path !== before) noteOpenInRecents(session);
  return reply;
}

/** Where the player picked to write a copy, kept while a save starts over. */
interface CopyPath {
  picked: string | null;
}

/**
 * Offers a copy of a save refused for `findings`, the document as it stood at `mark`; the session
 * keeps its own file and its edits. Resolves "outdated" when an edit landed before the copy was
 * written, which leaves it unwritten.
 */
async function offerCopy(
  session: SessionApi,
  findings: Issue[],
  copy: CopyPath,
  mark: number,
): Promise<"outdated" | "done"> {
  const own = savePath(session.getState());
  copy.picked = await checkSave(session, async () => {
    if (!(await confirmCopy(session, findings))) return null;
    if (copy.picked !== null) return copy.picked;
    return pickPath(session, own === null ? undefined : copyPath(own), SAVE_FILTER);
  });
  const { picked } = copy;
  if (picked === null) return "done";
  const end = await runWrite(
    session,
    () => ipc.saveCopy(picked),
    (result) => ({
      notice: t("status.links_broken.copied", { path: result.path }),
      saveError: null,
    }),
    saveFailed,
    mark,
  );
  return end === "outdated" ? end : "done";
}
