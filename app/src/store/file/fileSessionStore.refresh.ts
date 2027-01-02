import { isSgfError } from "../../api/errors";
import { onDocumentChanged } from "../../api/events";
import * as ipc from "../../api/ipc";
import type { DocumentChange } from "../../generated/DocumentChange";
import type { DocumentChanged } from "../../generated/DocumentChanged";
import type { OpenResult } from "../../generated/OpenResult";
import { DOCUMENT_KINDS } from "../../lib/documentKinds";
import { t } from "../../lib/i18n/index";
import { fileName } from "../../lib/paths";
import { enqueue } from "../editor/editQueue";
import { selectSystems, useEditorStore } from "../editorStore";
import type { FileSessionState } from "../fileSessionStore";
import { documentLoading, type SessionApi } from "./fileSessionStore.saveGate";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { issuesDocument, useIssuesStore } from "../issuesStore";
import { useKnownProblemsStore } from "./knownProblemsStore";
import { useUnfamiliarSaveStore } from "./unfamiliarSaveStore";
import { FILE_SCOPED } from "../resetScopes.file";
import { useSceneStore } from "../sceneStore";

/** The open document's file changed on disk, as the watcher or the focus check found it. */
export interface DiskChangeNote {
  change: DocumentChange;
  /** The user chose to keep editing; the badge stands in for the banner. */
  kept: boolean;
  /** When it was found, so a save made after it settles it. */
  at: number;
}

/** What the user says to a change on disk: read the file again, or go on with the edits. */
export type DiskChangeAnswer = "reload" | "keep";

type RefreshActions = Pick<FileSessionState, "noteDiskChange" | "answerDiskChange" | "checkDisk">;

/** What the window shows of a change on disk: the banner asking, the badge after Keep, or nothing. */
export function diskChangeShown(
  state: Pick<FileSessionState, "status" | "diskChange" | "savedAt">,
): "banner" | "badge" | null {
  const note = state.diskChange;
  if (state.status !== "ready" || note === null || note.change !== "changed") return null;
  if (state.savedAt !== null && state.savedAt >= note.at) return null;
  return note.kept ? "badge" : "banner";
}

/** Reading the open document's file again when something else changed it. */
export function refreshActions(session: SessionApi): RefreshActions {
  const { getState: get, setState: set } = session;
  /** Raises the banner, unless the badge already stands for an earlier change the user kept. */
  const ask = () => {
    if (diskChangeShown(get()) === "badge") return;
    set({ diskChange: { change: "changed", kept: false, at: Date.now() }, notice: null });
  };

  /**
   * Runs `read` in the edit queue, so an edit is either in the document it finds or made to the
   * one it leaves. Does nothing when another document was opened while it waited.
   */
  const inTurn = async (read: () => Promise<void>) => {
    const mine = issuesDocument();
    set({ rereading: true });
    try {
      await enqueue(async () => {
        const { status } = get();
        if (mine === issuesDocument() && status === "ready" && !documentLoading(get())) {
          await read();
        }
      });
    } finally {
      set({ rereading: false });
    }
  };

  const reread = async (discard: boolean) => {
    try {
      const result = await ipc.reloadDocument(discard);
      keepView(session, result);
      if (!discard) set({ notice: t("status.disk.reloaded", { file: fileName(result.path) }) });
    } catch (e) {
      if (!discard && isSgfError(e) && e.kind === "op") ask();
      else set({ error: ipc.errorMessage(e) });
    }
  };

  return {
    async noteDiskChange(changed) {
      const { status, path, kind, dirty, saving, rereading } = get();
      if (status !== "ready" || path !== changed.path) return;
      // One read at a time: a change found meanwhile is the one being read, and one found while a
      // copy is opening is looked for again if the file stays open.
      if (saving || rereading || documentLoading(get())) return;
      if (changed.change === "gone") {
        set({
          diskChange: { change: "gone", kept: false, at: Date.now() },
          notice: t("status.disk.gone", { file: fileName(path) }),
          error: null,
          errorKind: null,
        });
        return;
      }
      const alwaysAsks = kind !== null && DOCUMENT_KINDS[kind].diskChange.alwaysAsks;
      if (alwaysAsks || dirty || changed.dirty) {
        ask();
        return;
      }
      await inTurn(async () => {
        if (get().dirty) ask();
        else await reread(false);
      });
    },

    async answerDiskChange(answer) {
      const note = get().diskChange;
      if (note === null) return;
      if (answer === "keep") {
        set({ diskChange: { ...note, kept: true } });
        return;
      }
      // The bar says what Reload drops only once an edit has landed, so one still being applied
      // lands first and, if the bar hadn't warned of any, the user answers again.
      const warned = get().dirty;
      await inTurn(async () => {
        if (get().diskChange === note && (warned || !get().dirty)) await reread(true);
      });
    },

    async checkDisk() {
      if (get().status !== "ready") return;
      try {
        const changed = await ipc.checkDocumentOnDisk();
        if (changed !== null) await get().noteDiskChange(changed);
      } catch {
        return;
      }
    },
  };
}

/** The one subscription to the watcher's reports, held for the app's lifetime. */
let reports: Promise<() => void> | null = null;

/** Hands the watcher's reports to `note`, from the first document opened on. */
export function followDiskChanges(note: (changed: DocumentChanged) => void): void {
  reports ??= onDocumentChanged(note).catch(() => {
    reports = null;
    return () => undefined;
  });
}

/**
 * Takes `result` as the open document without the open's fresh start: the camera, the tilt and
 * the system view stay and the selection keeps the systems the file still holds, while the undo
 * history, the issues and what was read from the old bytes are dropped. Prepare's choices stay
 * and its preview follows the cleared history.
 */
export function keepView(session: SessionApi, result: OpenResult): void {
  const ids = new Set(result.galaxy.systems.map((s) => s.id));
  const editor = useEditorStore.getState();
  const selection = editor.selection.filter((id) => ids.has(id));
  const lane = editor.selectedLane;
  const selectedLane = lane !== null && ids.has(lane.a) && ids.has(lane.b) ? lane : null;
  const nebula = editor.selectedNebula;
  const selectedNebula = nebula !== null && nebula < result.galaxy.nebulae.length ? nebula : null;

  session.setState({
    ...documentState(result),
    dirty: false,
    error: null,
    errorKind: null,
    saveError: null,
    diskChange: null,
    saveAnywayPrompt: null,
    turnedOffAcknowledged: null,
  });
  for (const reset of FILE_SCOPED) reset();
  void useKnownProblemsStore.getState().read();
  const scene = useSceneStore.getState();
  if (scene.scene.kind === "system" && !ids.has(scene.scene.id)) scene.exitScene();
  editor.resetSession();
  useIssuesStore.getState().load(result.issues);
  useGalaxyStore.getState().load(result.galaxy, { keepView: true });
  void selectSystems(selection, false);
  useEditorStore.setState({ selectedLane, selectedNebula });
  void useGameDataStore.getState().onDocumentOpened();
  warmDocument(session);
}

/** What the session shows of the document `result` holds. */
export function documentState(result: OpenResult) {
  const { path, cloud, kind, title, meta, capabilities, painted } = result;
  return { path, cloud, kind, title, meta, capabilities, painted };
}

/**
 * Reads the details of every system of the document just landed, for the findings and the owners
 * only they give: the classifier can't name an event-spawned country before.
 */
export function warmDocument({ getState }: SessionApi): void {
  const opened = issuesDocument();
  const current = () => opened === issuesDocument();
  void ipc
    .warmDetails()
    .then((findings) => {
      if (current()) useIssuesStore.getState().warmed(findings);
      return useGameDataStore.getState().refreshSpecial();
    })
    .catch((e: unknown) => {
      if (current() && getState().status === "ready") getState().setError(ipc.errorMessage(e));
    })
    .finally(() => {
      if (current()) void useUnfamiliarSaveStore.getState().read();
    });
}
