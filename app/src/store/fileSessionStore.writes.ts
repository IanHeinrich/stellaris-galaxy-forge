import { save as saveDialog } from "@tauri-apps/plugin-dialog";
import { isSgfError } from "../api/errors";
import { onProgress } from "../api/events";
import * as ipc from "../api/ipc";
import type { SaveResult } from "../generated/SaveResult";
import { documentCapabilities } from "../lib/capabilities";
import { DOCUMENT_KINDS, isPaintTarget } from "../lib/documentKinds";
import { t } from "../lib/i18n";
import { paintLayer, scenarioHeaderName } from "../lib/paint";
import { fileName, isUnder, joinPath } from "../lib/paths";
import type { FileSessionState } from "./fileSessionStore";
import {
  askChangedOnDisk,
  checkSave,
  confirmCloudWrite,
  confirmGameRunning,
  confirmIssues,
  type SessionApi,
} from "./fileSessionStore.saveGate";
import { useGalaxyStore } from "./galaxyStore";
import { paintScenariosDir, standingProfile, usePaintModStore } from "./paintModStore";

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
    const picked = await checkSave(session, async () => {
      if (!(await confirmIssues(session, () => saveTo(defaultPath, filter)))) return null;
      const chosen = await saveDialog({ defaultPath, filters: [filter] });
      if (chosen === null) return null;
      const cloud = await ipc.isCloudSave(chosen).catch(() => false);
      if (cloud && !(await confirmCloudWrite(session, chosen))) return null;
      return (await confirmGameRunning(session)) ? chosen : null;
    });
    if (picked === null) return;
    const saved = await writeOwnFile(
      session,
      () => ipc.saveAs(picked),
      () => ipc.saveAs(picked, true),
    );
    if (saved) noteSavedIntoPaintMod(session);
  }

  return {
    async save() {
      const { status, saving, checkingSave, changedOnDiskPrompt, path, cloud } = get();
      if (status !== "ready" || saving || checkingSave || changedOnDiskPrompt !== null) return;
      if (path === null) {
        await get().saveAs();
        return;
      }
      const write = await checkSave(
        session,
        async () =>
          (await confirmIssues(session, () => get().save())) &&
          (!cloud || (await confirmCloudWrite(session, path))) &&
          (await confirmGameRunning(session)),
      );
      if (!write) return;
      await writeOwnFile(
        session,
        () => ipc.save(),
        () => ipc.save(true),
      );
    },

    async saveAs(defaultPath) {
      const { status, saving, checkingSave, changedOnDiskPrompt, kind, path, title } = get();
      if (status !== "ready" || saving || checkingSave || changedOnDiskPrompt !== null) return;
      const filter = DOCUMENT_KINDS[kind ?? "save"].fileFilter;
      const forPaintMod = paintLayer(get(), usePaintModStore.getState().paintMod);
      await saveTo(
        defaultPath ?? path ?? newFilePath(title, filter.extensions[0], forPaintMod),
        filter,
      );
    },

    async saveIntoPaintMod() {
      const dir = paintScenariosDir();
      const { kind, path, title } = get();
      if (!isPaintTarget(kind) || dir === null) return;
      const name = fileName(path) || defaultName(title, "txt");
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
      );
    },
  };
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
 * How a write ended: it landed, it failed with the error shown, or it was refused because
 * something else wrote the session's file since, which is left to the caller to ask about.
 */
type WriteOutcome = "written" | "failed" | "changed_on_disk";

/**
 * Runs `write`, reporting its progress until it settles; `settle` says what its result changes.
 * Resolves "written" once the write landed, so a caller can act on a save that actually happened.
 */
async function runWrite<T>(
  { getState, setState }: SessionApi,
  write: () => Promise<T>,
  settle: (result: T) => Partial<FileSessionState>,
): Promise<WriteOutcome> {
  setState({ saving: true });
  let unlisten: (() => void) | null = null;
  let outcome: WriteOutcome = "failed";
  try {
    unlisten = await onProgress((progress) => {
      if (getState().saving) setState({ progress });
    });
    const result = await write();
    setState({ ...settle(result), error: null, errorKind: null });
    outcome = "written";
  } catch (e) {
    if (isSgfError(e) && e.kind === "changed_on_disk") outcome = "changed_on_disk";
    else setState({ error: ipc.errorMessage(e), errorKind: isSgfError(e) ? e.kind : null });
  } finally {
    unlisten?.();
    setState({ saving: false, progress: null });
  }
  return outcome;
}

/**
 * Writes the session to its own file with `write`. When something else wrote that file since it
 * was opened or last saved, asks first: `overwrite` writes over it, or Save As picks elsewhere.
 * Resolves true once a write landed here.
 */
async function writeOwnFile(
  session: SessionApi,
  write: () => Promise<SaveResult>,
  overwrite: () => Promise<SaveResult>,
): Promise<boolean> {
  const outcome = await writeSave(session, write);
  if (outcome !== "changed_on_disk") return outcome === "written";
  const answer = await askChangedOnDisk(session);
  if (answer === "overwrite") return (await writeSave(session, overwrite)) === "written";
  if (answer === "save_as") await session.getState().saveAs();
  return false;
}

/** Writes the session to its own file: where it lands becomes the session's path. */
function writeSave(session: SessionApi, write: () => Promise<SaveResult>): Promise<WriteOutcome> {
  return runWrite(session, write, (result) => ({
    lastSave: result,
    path: result.path,
    cloud: result.cloud,
    dirty: result.dirty,
    savedAt: Date.now(),
    pausedSave: null,
  }));
}
