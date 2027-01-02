import { open } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { isSgfError } from "../api/errors";
import { onProgress } from "../api/events";
import * as ipc from "../api/ipc";
import type { BackupRow } from "../generated/BackupRow";
import type { Capabilities } from "../generated/Capabilities";
import type { CapabilityFlag } from "../lib/capabilities";
import type { DocumentChanged } from "../generated/DocumentChanged";
import type { DocumentKind } from "../generated/DocumentKind";
import type { ErrorKind } from "../generated/ErrorKind";
import type { ExportReport } from "../generated/ExportReport";
import type { ExportResult } from "../generated/ExportResult";
import type { Issue } from "../generated/Issue";
import type { OpenResult } from "../generated/OpenResult";
import type { Progress } from "../generated/Progress";
import type { SaveMeta } from "../generated/SaveMeta";
import type { SaveResult } from "../generated/SaveResult";
import type { ScenarioListing } from "../generated/ScenarioListing";
import type { ScenarioProfile } from "../generated/ScenarioProfile";
import { documentName, type BackupCopy } from "../lib/backups";
import { documentCapabilities, supports } from "../lib/capabilities";
import {
  paintLayer,
  scenarioForPaint,
  scenarioOpenPrompt,
  type ScenarioOpenPrompt,
} from "../lib/scenario/paint";
import type { AppIssue } from "../lib/issues";
import { t, type MessageArgs, type MessageKey } from "../lib/i18n";
import { fileName, samePath } from "../lib/paths";
import { enqueue } from "./editor/editQueue";
import { leaveActions, newLeaving, type Leaving } from "./file/fileSessionStore.leave";
import {
  documentState,
  followDiskChanges,
  refreshActions,
  warmDocument,
  type DiskChangeAnswer,
  type DiskChangeNote,
} from "./file/fileSessionStore.refresh";
import { documentLoading, saveGateActions, savesHeld } from "./file/fileSessionStore.saveGate";
import { SAVE_FILTER, SCENARIO_FILTER, writeActions } from "./file/fileSessionStore.writes";
import { useGalaxyStore } from "./galaxyStore";
import { chosenFolders, useGameDataStore } from "./gameDataStore";
import { useIssuesStore } from "./issuesStore";
import { useKnownProblemsStore } from "./file/knownProblemsStore";
import { useQuestionStore } from "./questionStore";
import { standingProfile, usePaintModStore } from "./file/paintModStore";
import { latest } from "./reads";
import { recentText, useRecentsStore } from "./file/recentsStore";

export type Status = "empty" | "loading" | "ready" | "error";

/** What a picked save is opened as: edited in place, or taken as the start of a scenario. */
export type OpenMode = "save" | "scenario";

/** How an open the user asked for ended: the document opened, it failed, or nothing happened. */
export type OpenOutcome = "opened" | "failed" | "cancelled";

/** A document that didn't open, as the Open screen tells of it. */
export interface FailedOpen {
  /** What the document goes by; null when nothing named it. */
  name: string | null;
  why: string;
  /** What its file's name says it holds. */
  kind: DocumentKind;
  /** The file has backups that can be restored or opened as a copy. */
  backups: boolean;
}

/** What the caller knows of a file it asks to open, beyond its path. */
export interface OpenRequest {
  /** Open a scenario file for the Paint a Galaxy mod, whatever the file says. */
  asPaint?: boolean;
  /** Take a save straight into a new scenario; only the Paint a Galaxy choice is asked. */
  asScenario?: boolean;
  /** The scenarios the Open screen lists, which say whether a file outside the mod is for it. */
  listings: readonly ScenarioListing[] | null;
}

/** What the user says to a save that found issues: go and look, write it anyway, or stop. */
export type SaveIssuesAnswer = "review" | "save" | "cancel";

/** A save waiting on that answer; `resolve` hands it back to the save that asked. */
export interface SaveIssuesPrompt {
  count: number;
  issues: AppIssue[];
  resolve(answer: SaveIssuesAnswer): void;
}

/** What the user says to a save whose file something else wrote since: write over it, save elsewhere, or stop. */
export type ChangedOnDiskAnswer = "overwrite" | "save_as" | "cancel";

/** A save waiting on that answer; `resolve` hands it back to the save that asked. */
export interface ChangedOnDiskPrompt {
  resolve(answer: ChangedOnDiskAnswer): void;
}

/** A save or a restore waiting for the user to agree; `resolve` hands the answer back to it. */
export interface SaveAnywayPrompt {
  title: MessageKey;
  question: MessageKey;
  /** What follows the question, a paragraph each. */
  more?: MessageKey[];
  /** The arguments of `title`, `question` and `more`. */
  args?: MessageArgs;
  /** What the button that agrees reads. */
  ok: MessageKey;
  /** The button that has focus as the question opens, which Enter presses. */
  focus: "ok" | "cancel";
  resolve(ok: boolean): void;
}

/**
 * A scenario file waiting on the Paint a Galaxy question before it opens; `resolve` hands back
 * the profile it opens under, or null when the user cancelled.
 */
export interface ScenarioPrompt {
  path: string;
  kind: Exclude<ScenarioOpenPrompt, "none">;
  /** The user asked to open it for the mod, whatever the file says. */
  forPaint: boolean;
  resolve(profile: ScenarioProfile | null): void;
}

/** A save the user left to go and look at the issues, and what it takes to pick it up again. */
export interface PausedSave {
  count: number;
  /** The issues it stopped on, agreed to when the save is picked up again. */
  keys: string[];
  resume(): Promise<void>;
}

export interface FileSessionState {
  status: Status;
  progress: Progress | null;
  /**
   * What is opening, named for the loading overlay; null unless a document is loading or settling.
   * A copy of a backup loads while the open document stays as it is.
   */
  loadingName: string | null;
  /** True once the galaxy has loaded but a scenario's owners pass hasn't landed yet. */
  settling: boolean;
  error: string | null;
  /** The error's kind, alongside its message; null whenever `error` is. */
  errorKind: ErrorKind | null;
  /** Why the last save didn't land, which an edit leaves standing; null once a save works. */
  saveError: string | null;
  /** The open that failed, while `status` is "error"; null for any other, and once its file is restored. */
  failedOpen: FailedOpen | null;
  /** A plain status message, such as what a save into the Paint a Galaxy mod says to do next. */
  notice: string | null;
  /** The notice about the last edit, which the next edit, undo or redo takes down; null for none. */
  editNotice: string | null;
  path: string | null;
  /** The backup the open document is a copy of, until it is saved; null for any other. */
  copy: BackupCopy | null;
  /** The format of the open document; null until one is open. */
  kind: DocumentKind | null;
  /** The document's own name: the empire's, or the scenario's. */
  title: string | null;
  meta: SaveMeta | null;
  /** What the open document supports; null until one is open. */
  capabilities: Capabilities | null;
  dirty: boolean;
  saving: boolean;
  /** A save is asking its questions before it writes; another save does nothing meanwhile. */
  checkingSave: boolean;
  /** The open document's file is being read again in place; a save or a restore waits for it. */
  rereading: boolean;
  lastSave: SaveResult | null;
  /** Where the last export landed and what it could not carry over; null until one is written. */
  lastExport: ExportResult | null;
  /** When the last export landed, by the machine's own clock. */
  exportedAt: number | null;
  /** When the last save landed, by the machine's own clock. */
  savedAt: number | null;
  /** The open file sits where Steam Cloud may overwrite it with its cloud copy. */
  cloud: boolean;
  /** The cloud path the user has already agreed to write this session. */
  cloudAcknowledged: string | null;
  /** The Stellaris process the user has already agreed to save this document while it runs. */
  gameAcknowledged: number | null;
  /** The turned-off edits the user has already agreed to save, with the problems in force then. */
  turnedOffAcknowledged: string | null;
  /** Keys of the warnings and errors the user has already agreed to save this document with. */
  dismissedIssues: string[];
  /** A save waiting for the user to say what to do about the issues it found. */
  saveIssuesPrompt: SaveIssuesPrompt | null;
  /** A save waiting for the user to say what to do about its file changing on disk. */
  changedOnDiskPrompt: ChangedOnDiskPrompt | null;
  /** A save waiting for the user to agree to a warning; clearing it unanswered answers no. */
  saveAnywayPrompt: SaveAnywayPrompt | null;
  /** The save the user left to go and look at the issues; null when none is waiting. */
  pausedSave: PausedSave | null;
  /** A save waiting for the user to say which way to open it. */
  pendingOpen: string | null;
  /** The pending save is already taken as a scenario, so only the Paint a Galaxy choice is asked. */
  pendingAsScenario: boolean;
  /** The backup being restored or opened as a copy, which a save on the way there leaves in place. */
  wantedBackup: string | null;
  /** The leaving of the open document that pending open is a step of. */
  pendingLeaving: Leaving | null;
  /** A scenario file waiting for the user to answer the Paint a Galaxy question. */
  scenarioPrompt: ScenarioPrompt | null;
  /** What an export would carry over under `profile`, waiting for the user to confirm or cancel it. */
  pendingExport: { report: ExportReport; profile: ScenarioProfile } | null;
  /** The open scenario carries Paint a Galaxy's scripts or flags, or Forge's header for the mod. */
  painted: boolean;
  /** The open scenario was started or opened under the mod's profile, whatever its bytes say. */
  paintChosen: boolean;
  /** The open scenario was just taken from a save, so it is offered to be prepared for a new game. */
  fromSave: boolean;

  /**
   * Resolves true when the document opened; false when it failed, or another open was in flight.
   * A scenario file is taken as written under `profile`; left out, as its bytes say.
   */
  openSave(path: string, profile?: ScenarioProfile): Promise<boolean>;
  /** Opens the scenario file at `path`, taken as written under `profile`; left out, as its bytes say. */
  openScenario(path: string, profile?: ScenarioProfile): Promise<boolean>;
  /** Opens the save at `path` as a new, unsaved scenario under `profile`; the save itself is untouched. */
  openScenarioFrom(path: string, profile?: ScenarioProfile): Promise<boolean>;
  /**
   * Opens `backup` of the file at `path` as a copy with no file of its own; the backup is only
   * read. Resolves false when nothing was tried: the player kept their edits, or a save or another
   * open was under way. Rejects when the backup can't be opened, leaving what is open as it was.
   */
  openCopy(path: string, backup: BackupRow): Promise<boolean>;
  /** Starts an empty, unsaved scenario, written under `profile`; left out, a plain one. */
  newScenario(
    name: string,
    radius: number,
    coreRadius: number,
    profile?: ScenarioProfile,
  ): Promise<boolean>;
  /**
   * Opens `path` as a save, a scenario file, or a save taken into a new scenario, once any
   * unsaved changes are agreed to go and any Paint a Galaxy question is answered.
   */
  openPath(path: string, mode: OpenMode, request: OpenRequest): Promise<OpenOutcome>;
  /** Opens `path`, asking first how a save is to be opened, or only the Paint a Galaxy choice. */
  requestOpen(path: string, request: OpenRequest): Promise<void>;
  /** Answers the pending open; null cancels it. */
  chooseOpenMode(mode: OpenMode | null): Promise<void>;
  /** Answers the Paint a Galaxy question with the profile to open under; null cancels the open. */
  answerScenarioPrompt(profile: ScenarioProfile | null): void;
  /**
   * Picks a save and opens it as `mode`, no dialog; `profile` is what a scenario made from the
   * pick is written under, the standing choice when left out.
   */
  pickAndOpen(mode: OpenMode, profile?: ScenarioProfile): Promise<void>;
  /** Picks a save or a scenario file and routes it as `requestOpen` does, over the Open screen's `listings`. */
  pickAndOpen(
    mode: undefined,
    profile: undefined,
    listings: readonly ScenarioListing[] | null,
  ): Promise<void>;
  /** Re-reads the open file from disk, discarding unsaved changes on confirmation. */
  reload(): Promise<void>;
  /** The open file's change on disk the user has yet to settle; null while there is none. */
  diskChange: DiskChangeNote | null;
  /**
   * What the watcher found of the open file: a scenario with no unsaved changes is read again,
   * anything else asks first.
   */
  noteDiskChange(changed: DocumentChanged): Promise<void>;
  /** Answers the banner a change on disk raised. */
  answerDiskChange(answer: DiskChangeAnswer): Promise<void>;
  /** Asks the shell how the open file stands on disk, as when the window gets focus back. */
  checkDisk(): Promise<void>;
  close(): Promise<void>;
  save(): Promise<void>;
  /** Asks where the file goes, starting at `defaultPath`; left out, its own path or a name for it. */
  saveAs(defaultPath?: string): Promise<void>;
  /** Save As into the mod's scenarios folder under the file's own name; nothing while that folder is unknown. */
  saveIntoPaintMod(): Promise<void>;
  /** Previews what exporting the open save carries over, and asks whether to write it. */
  exportScenario(): Promise<void>;
  /** Previews the pending export again under the standing profile; nothing once it is answered. */
  refreshExport(): Promise<void>;
  /** Answers the pending export: writes the scenario under `profile`, or cancels on null. */
  confirmExport(profile: ScenarioProfile | null): Promise<void>;
  /**
   * Runs `go`, which leaves the open document, once it may be left: every edit and save asked for
   * has landed, and nothing is unsaved, the player saved it here, or said to go without. Null
   * when it stays. `go` runs in the same step as that is found, and has to stop edits as it
   * starts: by opening another document, or by holding the edit queue. A leaving that waits on
   * something else asks first and then hands `leaving` on, and is asked about again only for
   * what changed since.
   */
  leave<T>(go: () => Promise<T>, leaving?: Leaving): Promise<{ left: T } | null>;
  /** Asks ahead whether the document may be left; what goes on to leave it does so by `leave`. */
  confirmDiscard(leaving?: Leaving): Promise<boolean>;
  /** Answers the dialog a save raised over its issues. */
  answerSaveIssues(answer: SaveIssuesAnswer): void;
  /** Answers the dialog a save raised over its file changing on disk. */
  answerChangedOnDisk(answer: ChangedOnDiskAnswer): void;
  /** Answers the warning a save raised: true goes on with it, false writes nothing. */
  answerSaveAnyway(ok: boolean): void;
  /** Writes the paused save, with the issues it stopped on already agreed to. */
  resumePausedSave(): Promise<void>;
  /** Drops the paused save, writing nothing and agreeing to nothing. */
  dismissPausedSave(): void;
  /**
   * What an edit, an undo or a redo left of the session; `meta` is null for a document without
   * any. Every question about the document goes, since what it says may no longer be so.
   */
  noteEdit(patch: {
    issues: Issue[];
    dirty: boolean;
    title?: string;
    meta?: SaveMeta | null;
  }): void;
  setError(message: string | null): void;
  setNotice(message: string | null): void;
  /** Says `message` until the next edit, undo or redo. */
  setEditNotice(message: string): void;
}

const INITIAL = {
  status: "empty" as Status,
  progress: null as Progress | null,
  loadingName: null as string | null,
  settling: false,
  error: null as string | null,
  errorKind: null as ErrorKind | null,
  saveError: null as string | null,
  failedOpen: null as FailedOpen | null,
  notice: null as string | null,
  editNotice: null as string | null,
  path: null as string | null,
  copy: null as BackupCopy | null,
  kind: null as DocumentKind | null,
  title: null as string | null,
  meta: null as SaveMeta | null,
  capabilities: null as Capabilities | null,
  dirty: false,
  saving: false,
  checkingSave: false,
  rereading: false,
  lastSave: null as SaveResult | null,
  lastExport: null as ExportResult | null,
  exportedAt: null as number | null,
  savedAt: null as number | null,
  cloud: false,
  cloudAcknowledged: null as string | null,
  gameAcknowledged: null as number | null,
  turnedOffAcknowledged: null as string | null,
  dismissedIssues: [] as string[],
  saveIssuesPrompt: null as SaveIssuesPrompt | null,
  changedOnDiskPrompt: null as ChangedOnDiskPrompt | null,
  saveAnywayPrompt: null as SaveAnywayPrompt | null,
  pausedSave: null as PausedSave | null,
  diskChange: null as DiskChangeNote | null,
  pendingOpen: null as string | null,
  pendingAsScenario: false,
  pendingLeaving: null as Leaving | null,
  wantedBackup: null as string | null,
  scenarioPrompt: null as ScenarioPrompt | null,
  pendingExport: null as { report: ExportReport; profile: ScenarioProfile } | null,
  painted: false,
  paintChosen: false,
  fromSave: false,
} satisfies Partial<FileSessionState>;

export const useFileSessionStore = create<FileSessionState>((set, get, session) => ({
  ...INITIAL,
  ...writeActions(session, () => opens.current()),
  ...saveGateActions(session),
  ...leaveActions(session),
  ...refreshActions(session),

  openSave(path, profile) {
    return openDocument(path, () => ipc.openDocument(path), { profile });
  },

  async openScenario(path, profile) {
    if (get().saving) return false;
    return (await leaveFor(() => get().openSave(path, profile))) ?? false;
  },

  openScenarioFrom(path, profile = "plain") {
    return openDocument(null, () => ipc.openAsScenario(path, profile), {
      name: fileName(path),
      profile,
      source: path,
      fromSave: true,
    });
  },

  async openCopy(path, backup) {
    if (get().saving || savesHeld(get())) return false;
    const copy = { file: path, backup };
    const name = documentName({ path: null, title: null, copy });
    const read = async () => {
      if (savesHeld(get())) return null;
      set({ loadingName: name });
      let result: OpenResult;
      try {
        // The shell keeps the open document when this fails, so it is only left once this lands.
        result = await reportingProgress(() => ipc.openBackupCopy(path, backup.path));
      } catch (e) {
        set({ loadingName: null, progress: null });
        void get().checkDisk();
        throw e;
      }
      set({ loadingName: null, progress: null });
      // Started before the queue is let go, so an edit waiting there is dropped, not made to the copy.
      return { opening: openDocument(null, async () => result, { name, copy }) };
    };
    set({ wantedBackup: backup.path });
    try {
      const left = await get().leave(() => enqueue(read));
      return (await left?.left?.opening) ?? false;
    } finally {
      set({ wantedBackup: null });
    }
  },

  async newScenario(name, radius, coreRadius, profile = "plain") {
    if (get().saving) return false;
    const create = () => ipc.newScenario(name, radius, coreRadius, profile);
    return (await leaveFor(() => openDocument(null, create, { name, profile }))) ?? false;
  },

  async openPath(path, mode, { asPaint = false, listings }) {
    const leaving = newLeaving();
    if (get().saving || !(await get().confirmDiscard(leaving))) return "cancelled";
    return openAs(path, mode, asPaint, listings, leaving);
  },

  async requestOpen(path, { asScenario = false, listings }) {
    const leaving = newLeaving();
    if (get().saving || !(await get().confirmDiscard(leaving))) return;
    if (asScenario) set({ pendingOpen: path, pendingAsScenario: true, pendingLeaving: leaving });
    else await routeOpen(path, listings, leaving);
  },

  async chooseOpenMode(mode) {
    const { pendingOpen: path, pendingLeaving } = get();
    set({ pendingOpen: null, pendingAsScenario: false, pendingLeaving: null });
    if (path === null || mode === null) return;
    await openAs(path, mode, false, null, pendingLeaving ?? newLeaving());
  },

  answerScenarioPrompt(profile) {
    const prompt = get().scenarioPrompt;
    set({ scenarioPrompt: null });
    prompt?.resolve(profile);
  },

  async pickAndOpen(
    mode?: OpenMode,
    profile: ScenarioProfile = standingProfile(),
    listings: readonly ScenarioListing[] | null = null,
  ) {
    const leaving = newLeaving();
    if (get().saving || !(await get().confirmDiscard(leaving))) return;
    const [defaultPath] = await ipc.saveDirs(chosenFolders()).catch(() => []);
    const picked = await open({
      defaultPath,
      filters:
        mode === undefined
          ? [
              { name: t("status.open.all_supported"), extensions: ["sav", "txt"] },
              SAVE_FILTER,
              SCENARIO_FILTER,
            ]
          : [SAVE_FILTER],
      multiple: false,
      directory: false,
    });
    if (typeof picked !== "string") return;
    if (mode === undefined) {
      await routeOpen(picked, listings, leaving);
    } else {
      const open = () =>
        mode === "scenario" ? get().openScenarioFrom(picked, profile) : get().openSave(picked);
      await get().leave(open, leaving);
    }
  },

  async reload() {
    if (get().path === null || get().saving) return;
    await get().leave(async () => {
      // Saving on the way here can have given it another file.
      const { path, paintChosen } = get();
      if (path === null) return;
      // What the user said of the file when opening it is not in its bytes, so it is said again.
      await openDocument(path, () => ipc.openDocument(path), {
        profile: paintChosen ? "paint_a_galaxy" : "plain",
      });
    });
  },

  async close() {
    if (get().saving) return;
    const close = async () => {
      try {
        await ipc.closeDocument();
      } finally {
        set({ ...INITIAL });
      }
    };
    await get().leave(() => enqueue(close));
  },

  noteEdit({ issues, dirty, title, meta }) {
    const { notice, editNotice } = get();
    useQuestionStore.getState().forgetDocument();
    get().answerSaveIssues("cancel");
    get().answerChangedOnDisk("cancel");
    get().answerSaveAnyway(false);
    set({
      dirty,
      error: null,
      errorKind: null,
      // A notice that has taken the place of the last edit's stays.
      notice: notice === editNotice ? null : notice,
      editNotice: null,
      ...(title === undefined ? {} : { title }),
      ...(meta == null ? {} : { meta }),
    });
    useIssuesStore.getState().setFindings(issues);
  },

  setError(message) {
    set({ error: message, errorKind: null });
  },

  setNotice(message) {
    set({ notice: message });
  },

  setEditNotice(message) {
    set({ notice: message, editNotice: message });
  },
}));

/** Puts the message of `promise`'s failure on the session, where every other failure lands. */
export function reportFailure(promise: Promise<unknown>): void {
  promise.catch((e: unknown) => useFileSessionStore.getState().setError(ipc.errorMessage(e)));
}

/** Takes down why the file at `path` didn't open, once a backup has replaced it. */
export function forgetFailedOpen(path: string): void {
  const { failedOpen, error, path: file } = useFileSessionStore.getState();
  if (failedOpen === null || file === null || !samePath(file, path)) return;
  useFileSessionStore.setState({
    failedOpen: null,
    ...(error === failedOpen.why ? { error: null, errorKind: null } : {}),
  });
}

/** Whether the open document supports `cap`, as `documentCapabilities` reads it. */
export function canEdit(cap: CapabilityFlag): boolean {
  return supports(documentCapabilities(useFileSessionStore.getState()), cap);
}

/** The same fact, for a component. */
export function useCanEdit(cap: CapabilityFlag): boolean {
  return useFileSessionStore((s) => supports(documentCapabilities(s), cap));
}

/** Whether the open document is written for the Paint a Galaxy mod, for a component. */
export function usePaintLayer(): boolean {
  const paintMod = usePaintModStore((s) => s.paintMod);
  return useFileSessionStore((s) => paintLayer(s, paintMod));
}

/** The same fact outside React. */
export function getPaintLayer(): boolean {
  return paintLayer(useFileSessionStore.getState(), usePaintModStore.getState().paintMod);
}

export function isSavePath(path: string): boolean {
  return path.toLowerCase().endsWith(".sav");
}

/** The open a late answer still belongs to; a newer open leaves the older one's to nobody. */
const opens = latest();

/** Runs `load`, the shell reading a document, with its progress on the session. */
async function reportingProgress(load: () => Promise<OpenResult>): Promise<OpenResult> {
  const { getState, setState } = useFileSessionStore;
  const unlisten = await onProgress((progress) => {
    if (documentLoading(getState())) setState({ progress });
  });
  try {
    return await load();
  } finally {
    unlisten();
  }
}

/** What an open says of its document beyond its bytes: the name it loads under, and its profile. */
interface OpenOptions {
  /** Named for the loading overlay; left out, the file's own name. */
  name?: string;
  /** What the document is written under; left out, the layer follows its bytes alone. */
  profile?: ScenarioProfile;
  /** The file it is read from, when the document doesn't keep that as its own path. */
  source?: string;
  /** The document is a scenario just taken from a save. */
  fromSave?: boolean;
  /** The document is a copy of a backup. */
  copy?: BackupCopy | null;
}

/**
 * The one path every open takes: `path` is the file it comes from, null for a new document, and
 * `profile` what it is written under, which a file with no systems yet cannot show.
 */
async function openDocument(
  path: string | null,
  load: () => Promise<OpenResult>,
  { name, profile, source, fromSave = false, copy = null }: OpenOptions = {},
): Promise<boolean> {
  const { getState, setState } = useFileSessionStore;
  // One document opens at a time: a second ask is refused rather than queued behind it.
  if (documentLoading(getState())) return false;
  const mine = opens.next();
  const loadingName = name ?? (fileName(path) || null);
  setState({ ...INITIAL, status: "loading", path, loadingName });
  try {
    const result = await reportingProgress(load);
    // What the document supports settles before the galaxy lands: the map reads it as it loads.
    setState({
      status: "ready",
      progress: null,
      ...documentState(result),
      copy,
      paintChosen: profile === "paint_a_galaxy",
      fromSave,
    });
    useIssuesStore.getState().load(result.issues);
    void useKnownProblemsStore.getState().read();
    if (result.path !== null) {
      useRecentsStore.getState().noteOpened({
        kind: result.kind,
        path: result.path,
        ...recentText(result.kind, result.title, result.meta, result.galaxy.systems.length),
      });
    }
    useGalaxyStore.getState().load(result.galaxy);
    followDiskChanges((changed) => void getState().noteDiskChange(changed));
    if (result.capabilities.scripted_owners && useGameDataStore.getState().status === "ready") {
      setState({ settling: true });
      try {
        await useGameDataStore.getState().onDocumentOpened();
      } finally {
        setState({ settling: false, loadingName: null });
      }
    } else {
      void useGameDataStore.getState().onDocumentOpened();
      setState({ loadingName: null });
    }
    warmDocument(useFileSessionStore);
    return true;
  } catch (e) {
    // A failed open leaves the previous session alive on the Rust side.
    await ipc.closeDocument().catch(() => undefined);
    const file = path ?? source ?? null;
    const why = ipc.errorMessage(e);
    const kind = file === null || !isSavePath(file) ? "scenario" : "save";
    setState({
      ...INITIAL,
      status: "error",
      error: why,
      errorKind: isSgfError(e) ? e.kind : null,
      failedOpen: { name: loadingName, why, kind, backups: false },
      path: file,
    });
    if (file !== null) void findBackups(file, mine);
    return false;
  }
}

/** Offers the backups of `file`, which open `mine` failed on, when one of them can be read. */
async function findBackups(file: string, mine: number): Promise<void> {
  const rows = await ipc.listBackups(file).catch(() => []);
  const { failedOpen } = useFileSessionStore.getState();
  if (!opens.is(mine) || failedOpen === null) return;
  if (rows.every((row) => row.holds.kind === "unreadable")) return;
  useFileSessionStore.setState({ failedOpen: { ...failedOpen, backups: true } });
}

/**
 * The profile the scenario file at `path` opens under, once the Paint a Galaxy question is
 * answered where it has to be asked; null when the user cancelled. A file no listing covers is
 * read from disk for its dialect.
 */
async function askScenarioOpen(
  path: string,
  listings: readonly ScenarioListing[] | null,
  asPaint = false,
): Promise<ScenarioProfile | null> {
  const { paintMod, warnNotForPaint } = usePaintModStore.getState();
  const forPaint =
    asPaint ||
    (scenarioForPaint(path, listings, paintMod) ??
      (await ipc.scenarioPainted(path).catch(() => null)));
  const kind = scenarioOpenPrompt(forPaint, paintMod, warnNotForPaint);
  const profile: ScenarioProfile = asPaint ? "paint_a_galaxy" : "plain";
  if (kind === "none") return profile;
  return new Promise((resolve) => {
    useFileSessionStore.setState({
      scenarioPrompt: {
        path,
        kind,
        forPaint: asPaint,
        resolve: (answer) => resolve(answer === null ? null : asPaint ? profile : answer),
      },
    });
  });
}

/** How a file of each kind is opened from its path: a save first asks how to open it. */
const ROUTES: Record<
  DocumentKind,
  (path: string, listings: readonly ScenarioListing[] | null, leaving: Leaving) => Promise<void>
> = {
  save: async (path, _listings, leaving) =>
    useFileSessionStore.setState({
      pendingOpen: path,
      pendingAsScenario: false,
      pendingLeaving: leaving,
    }),
  scenario: async (path, listings, leaving) => {
    await OPENERS.scenario(path, false, listings, leaving);
  },
};

/** A scenario opens once any Paint a Galaxy question is answered; a save first asks how to open it. */
async function routeOpen(
  path: string,
  listings: readonly ScenarioListing[] | null,
  leaving: Leaving,
): Promise<void> {
  await ROUTES[await kindOf(path)](path, listings, leaving);
}

/**
 * Opens `path` once its discard is agreed to: a save as itself or taken into a new scenario, a
 * scenario file once any Paint a Galaxy question is answered.
 */
async function openAs(
  path: string,
  mode: OpenMode,
  asPaint: boolean,
  listings: readonly ScenarioListing[] | null,
  leaving: Leaving,
): Promise<OpenOutcome> {
  const { openScenarioFrom } = useFileSessionStore.getState();
  const opened =
    mode === "scenario"
      ? await leaveFor(() => openScenarioFrom(path, standingProfile()), leaving)
      : await OPENERS[await kindOf(path)](path, asPaint, listings, leaving);
  if (opened === null) return "cancelled";
  return opened ? "opened" : "failed";
}

/** The kind the file at `path` holds, read from its bytes; by its extension if the probe fails. */
function kindOf(path: string): Promise<DocumentKind> {
  return ipc.documentKind(path).catch(() => (isSavePath(path) ? "save" : "scenario"));
}

/** Leaves the open document for what `open` opens, and answers whether it did; null when it stays. */
async function leaveFor(open: () => Promise<boolean>, leaving?: Leaving): Promise<boolean | null> {
  return (await useFileSessionStore.getState().leave(open, leaving))?.left ?? null;
}

/** Opens a file of each kind as itself: true once it opened, null when the user cancelled. */
type Opener = (
  path: string,
  asPaint: boolean,
  listings: readonly ScenarioListing[] | null,
  leaving: Leaving,
) => Promise<boolean | null>;

const OPENERS: Record<DocumentKind, Opener> = {
  save: (path, _asPaint, _listings, leaving) =>
    leaveFor(() => useFileSessionStore.getState().openSave(path), leaving),
  async scenario(path, asPaint, listings, leaving) {
    const profile = await askScenarioOpen(path, listings, asPaint);
    if (profile === null) return null;
    return leaveFor(() => useFileSessionStore.getState().openSave(path, profile), leaving);
  },
};

/** Whether the open document's systems are rolled from their initializers, stars included. */
function rollsStars(): boolean {
  return documentCapabilities(useFileSessionStore.getState()).rolled_layout;
}

/**
 * Reads the open document's galaxy again, for when game data changes the star each of its rolled
 * systems is drawn as. A save's stars are its own, and a galaxy that can't be read keeps the
 * stars it has.
 */
export async function redrawStars(): Promise<void> {
  const mine = opens.current();
  if (!rollsStars()) return;
  const galaxy = await ipc.getGalaxy().catch(() => null);
  if (galaxy !== null && opens.is(mine) && rollsStars()) {
    useGalaxyStore.getState().applyDelta({ systems: galaxy.systems });
  }
}
