import { create } from "zustand";
import { onKnownProblemsChanged, onUpdateProgress } from "../api/events";
import * as ipc from "../api/ipc";
import type { UpdateProgress } from "../generated/UpdateProgress";
import type { UpdateView } from "../generated/UpdateView";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { useKnownProblemsStore } from "./knownProblemsStore";
import { useOpCheckStore } from "./opCheckStore";
import { PREF_KEYS } from "./prefKeys";
import { isBoolean, isString, prefField } from "./prefs";

/** `installing` runs from the question about unsaved changes until the app closes. */
export type UpdateStatus =
  "idle" | "checking" | "current" | "available" | "downloading" | "installing" | "failed";

export interface UpdateState {
  status: UpdateStatus;
  /** The running version: seeded from the package, then what the last check compared against. */
  version: string | null;
  update: UpdateView | null;
  /** Where the releases live: the constant the app ships with until a check names it. */
  releasesUrl: string;
  progress: UpdateProgress | null;
  error: string | null;
  dialog: boolean;
  /** The version the user asked not to be told about again; `""` when there is none. */
  skipped: string;
  /** The version the dialog has already opened itself for; `""` when there is none. */
  noticed: string;
  checkAtStart: boolean;

  /**
   * Tells the shell whether it may download the edits known to be broken, reads the running
   * version and, with the preference on, checks once at launch.
   */
  start(): Promise<void>;
  /** Asks the endpoint what it offers; a manual check reports itself in the dialog either way. */
  check(manual: boolean): Promise<void>;
  showDialog(): void;
  dismissDialog(): void;
  /** Takes this version off the badge for good. */
  skip(): void;
  /** Downloads the update, asks about unsaved changes and hands over; a no leaves it to be tried again. */
  install(): Promise<void>;
  openReleases(): Promise<void>;
  /** Opens the app's Workshop page, where a player can rate it. */
  openWorkshop(): Promise<void>;
  setCheckAtStart(on: boolean): void;
}

/** True when there is an update to shout about: one was found, and the user has not skipped it. */
export const updateReady = (s: UpdateState) =>
  s.status === "available" && s.update !== null && s.update.version !== s.skipped;

/** Whether an install is under way, from the click until the app closes. */
export const updateBusy = (status: UpdateStatus) =>
  status === "downloading" || status === "installing";

const SKIPPED = prefField(PREF_KEYS.skippedUpdate, "", isString);
const NOTICED = prefField(PREF_KEYS.noticedUpdate, "", isString);
const CHECK_AT_START = prefField(PREF_KEYS.checkAtStart, true, isBoolean);

/** Resolves once no write of the open document is in flight. */
function saveSettled(): Promise<void> {
  return new Promise((resolve) => {
    if (!useFileSessionStore.getState().saving) {
      resolve();
      return;
    }
    const unsubscribe = useFileSessionStore.subscribe((s) => {
      if (s.saving) return;
      unsubscribe();
      resolve();
    });
  });
}

/** Whether the session as it stands can go: every edit and save has landed, and any changes left may be discarded. */
async function readyToClose(): Promise<boolean> {
  // The dialog has to mount first: it takes the focus, and a field that loses it commits its text.
  await new Promise((resolve) => setTimeout(resolve));
  // An edit that builds no op changes nothing, and lands after every edit queued before it.
  await useEditorStore.getState().applyOp(() => null);
  do {
    await saveSettled();
    if (!(await useFileSessionStore.getState().confirmDiscard())) return false;
  } while (useFileSessionStore.getState().saving);
  return true;
}

/** Opens `url` in the user's browser; a refusal shows in the dialog. */
async function openPage(url: string): Promise<void> {
  try {
    await ipc.openUrl(url);
  } catch (e) {
    useUpdateStore.setState({ error: ipc.errorMessage(e) });
  }
}

/** Reads the known problems again whenever they change, and asks about every op again. */
async function followKnownProblems(): Promise<void> {
  try {
    await onKnownProblemsChanged(() => {
      useOpCheckStore.getState().askAgain();
      if (useFileSessionStore.getState().status === "ready") {
        void useKnownProblemsStore.getState().read();
      }
    });
  } catch {
    // The answers on screen may then be old, and applying an edit still asks the core.
  }
}

/** Passes the preference to the shell, which downloads nothing until it is told. */
async function allowKnownProblems(allowed: boolean): Promise<void> {
  try {
    await ipc.allowKnownProblems(allowed);
  } catch {
    // Without the list every edit is on, as it is offline.
  }
}

export const useUpdateStore = create<UpdateState>((set, get) => ({
  status: "idle",
  version: null,
  update: null,
  releasesUrl: ipc.RELEASES_URL,
  progress: null,
  error: null,
  dialog: false,
  skipped: SKIPPED.read(),
  noticed: NOTICED.read(),
  checkAtStart: CHECK_AT_START.read(),

  async start() {
    await followKnownProblems();
    // The shell is told in a dev build too, where it can read a local list and downloads nothing.
    void allowKnownProblems(get().checkAtStart);
    // A dev build is served by Vite and has no bundle to replace, so there is nothing to offer.
    if (import.meta.env.DEV) return;
    try {
      set({ version: await ipc.appVersion() });
    } catch {
      // The menu can read "version unknown"; a check answers with the running version anyway.
    }
    if (get().checkAtStart) await get().check(false);
  },

  async check(manual) {
    if (updateBusy(get().status)) {
      if (manual) get().showDialog();
      return;
    }
    set({ status: "checking", error: null });
    try {
      const result = await ipc.checkForUpdate();
      const found = result.update;
      // A version a check finds by itself is worth interrupting for once; after that the badge carries it.
      const notice =
        found !== null &&
        !manual &&
        found.version !== get().skipped &&
        found.version !== get().noticed
          ? found.version
          : null;
      if (notice !== null) NOTICED.save(notice);
      set({
        status: found === null ? "current" : "available",
        version: result.current,
        update: found,
        releasesUrl: result.releases_url,
        dialog: manual || notice !== null,
        noticed: notice ?? get().noticed,
      });
    } catch (e) {
      // Being offline is the normal reason a check fails, so only a check the user asked for says so.
      set({ status: "failed", error: ipc.errorMessage(e), dialog: manual });
    }
  },

  showDialog() {
    set({ dialog: true });
  },

  dismissDialog() {
    if (get().status === "installing") return;
    set({ dialog: false });
  },

  skip() {
    const { update, status } = get();
    if (update === null || updateBusy(status)) return;
    SKIPPED.save(update.version);
    set({ skipped: update.version, dialog: false });
  },

  async install() {
    if (get().status !== "available") return;
    set({ status: "downloading", progress: null, error: null });
    let unlisten: (() => void) | null = null;
    try {
      unlisten = await onUpdateProgress((progress) => set({ progress }));
      await ipc.downloadUpdate();
      // On Windows the installer ends this process from inside the command and the window's close
      // hook never runs, so this is where discarding is asked. The dialog holds the whole window
      // from here, so nothing can be edited after the answer.
      set({ status: "installing", dialog: true });
      if (await readyToClose()) await ipc.installUpdate();
      else set({ status: "available" });
    } catch (e) {
      // The backend keeps the update parked, so the dialog comes back with the error over a retry.
      set({ status: "available", error: ipc.errorMessage(e), dialog: true });
    } finally {
      unlisten?.();
    }
  },

  openReleases: () => openPage(get().releasesUrl),
  openWorkshop: () => openPage(ipc.WORKSHOP_URL),

  setCheckAtStart(on) {
    CHECK_AT_START.save(on);
    set({ checkAtStart: on });
    void allowKnownProblems(on);
  },
}));
