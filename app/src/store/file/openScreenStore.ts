import { getCurrentWindow } from "@tauri-apps/api/window";
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { BackupRow } from "../../generated/BackupRow";
import type { CampaignListing } from "../../generated/CampaignListing";
import type { GalaxySettings } from "../../generated/GalaxySettings";
import type { SaveFile } from "../../generated/SaveFile";
import type { ScenarioListing } from "../../generated/ScenarioListing";
import { t, type MessageRef } from "../../lib/i18n/index";
import { campaignsToRead, recentKey, type OpenLists, type OpenTab } from "../../lib/openRows";
import { useFileSessionStore, type OpenMode } from "../fileSessionStore";
import { noteOpenInRecents } from "./fileSessionStore.writes";
import { chosenFolders } from "../gameDataStore";
import { useLayoutStore } from "../app/layoutStore";
import { backupActions, type ShownBackups } from "./openScreenStore.backups";
import { keyedReads, latest } from "../reads";
import { useRecentsStore } from "./recentsStore";

/** A save's galaxy settings as the details pane has them: still reading, read, or failed. */
export type SaveDetails =
  | { status: "loading" }
  | { status: "ready"; settings: GalaxySettings }
  | { status: "error"; message: string };

/** One read per file version: a save written since reads again. */
export function detailsKey(path: string, modified: number): string {
  return `${modified}:${path}`;
}

export interface OpenScreenState extends OpenLists {
  /** The path of the row a document is being opened from. */
  busy: string | null;
  rowError: { path: string; message: string } | null;
  /** Galaxy settings by `detailsKey`. */
  details: Record<string, SaveDetails>;
  /** The key of the selected row; null, or a row no longer listed, stands for the first. */
  selected: string | null;
  /** The details are open as a sheet over the list, which shows only where the pane has no room. */
  sheet: boolean;
  /** Null until the details pane shows a file. */
  backups: ShownBackups | null;
  /** The file File → Backups… asked for, until the details pane shows one. */
  backupsWanted: string | null;

  select(key: string | null): void;
  setSheet(open: boolean): void;
  setFilter(filter: string): void;
  setTab(tab: OpenTab): void;
  /** Reads the galaxy settings of the save at `path` once per `modified`. */
  loadDetails(path: string, modified: number): Promise<void>;
  /** Takes the file at `path` as the one shown and lists its backups; null shows none. */
  showBackups(path: string | null): Promise<void>;
  /** Lists the shown file's backups again, as after a restore or while the window was away. */
  rereadBackups(): Promise<void>;
  /** Puts `backup` back as the shown file once the player agrees, and reads the lists again. */
  restore(backup: BackupRow): Promise<void>;
  /** Opens `backup` of the shown file as a copy to look at, reporting failure over the backups. */
  openCopy(backup: BackupRow): Promise<void>;
  /**
   * Keeps `backup` whatever saving deletes, or lets it be deleted again; does nothing while a
   * save or a restore is asking or writing.
   */
  keep(backup: BackupRow, keep: boolean): Promise<void>;
  /**
   * Reads both lists again, since the game writes saves while the app runs, keeping the open
   * campaign while it is still there; a call while a read is under way joins it.
   */
  load(): Promise<void>;
  /** Expands one campaign folder, reading its saves the first time. */
  expand(dir: string): Promise<void>;
  collapse(): void;
  toggle(dir: string): Promise<void>;
  /**
   * Opens `path` as a save or as a scenario, reporting failure on the row it came from. A
   * scenario file asks the Paint a Galaxy question first where it has to, and `asPaint` opens
   * it for the mod whatever the file says.
   */
  open(path: string, mode: OpenMode, asPaint?: boolean): Promise<void>;
  forget(path: string): void;
  /** Empties the recent list. */
  clear(): void;
}

const INITIAL = {
  filter: "",
  tab: "all" as OpenTab,
  campaigns: null as CampaignListing[] | null,
  campaignsError: null as string | null,
  scenarios: null as ScenarioListing[] | null,
  scenariosError: null as string | null,
  scenarioNotices: [] as MessageRef[],
  files: {} as Record<string, SaveFile[]>,
  fileErrors: {} as Record<string, string>,
  expanded: null as string | null,
  loadingDirs: [] as string[],
  missing: [] as string[],
  busy: null as string | null,
  rowError: null as { path: string; message: string } | null,
  details: {} as Record<string, SaveDetails>,
  selected: null as string | null,
  sheet: false,
  backups: null as ShownBackups | null,
  backupsWanted: null as string | null,
};

/**
 * The read the lists come from, its promise while it is under way, and the campaign folders
 * asked for since it started, a failed one included.
 */
const lists = latest();
let reading: Promise<void> | null = null;
const listedDirs = new Set<string>();

const settingsReads = keyedReads(([{ path }]: SaveFileAsk[]) => ipc.saveDetails(path), {
  key: ({ path, modified }) => detailsKey(path, modified),
  batch: 1,
  answered: ([ask], settings) => putDetails(ask, { status: "ready", settings }),
  failed: ([ask], message) => putDetails(ask, { status: "error", message }),
});

/** A save as it stood when the list was read. */
type SaveFileAsk = Pick<SaveFile, "path" | "modified">;

function putDetails({ path, modified }: SaveFileAsk, entry: SaveDetails): void {
  const { details } = useOpenScreenStore.getState();
  useOpenScreenStore.setState({ details: { ...details, [detailsKey(path, modified)]: entry } });
}

/** Drops everything read so far; the next `load` reads again. */
export function resetOpenScreen(): void {
  lists.next();
  reading = null;
  listedDirs.clear();
  settingsReads.clear();
  useOpenScreenStore.setState({ ...INITIAL });
}

/**
 * Reads both lists again now, overtaking a read under way, as when the user folder changes; a
 * screen that has read nothing yet waits for its own first read.
 */
export function rereadOpenScreen(): Promise<void> {
  const { campaigns, scenarios } = useOpenScreenStore.getState();
  if (reading === null && campaigns === null && scenarios === null) return Promise.resolve();
  reading = null;
  return useOpenScreenStore.getState().load();
}

/** Forgets what was selected and what a restore said, for a screen that shows anew. */
export function startOpenScreen(): void {
  const { selected, sheet, backups, backupsWanted } = INITIAL;
  useOpenScreenStore.setState({ selected, sheet, backups, backupsWanted });
}

/**
 * File → Open…: the dialog over an open document, or, while the Open screen already shows as
 * the start screen or the dialog, its lists read again.
 */
export function showOpenScreen(): void {
  const layout = useLayoutStore.getState();
  if (useFileSessionStore.getState().status === "ready" && !layout.openDialog) {
    startOpenScreen();
    layout.showOpenDialog();
    return;
  }
  void useOpenScreenStore.getState().load();
}

/** File → Backups…: the Open screen on the open document's file, with its backups in view. */
export function showFileBackups(): void {
  const { path } = useFileSessionStore.getState();
  if (path === null) return;
  if (!useRecentsStore.getState().recents.some((doc) => doc.path === path)) {
    noteOpenInRecents(useFileSessionStore);
  }
  showOpenScreen();
  useOpenScreenStore.setState({
    tab: "recent",
    filter: "",
    selected: recentKey(path),
    sheet: true,
    backupsWanted: path,
  });
}

/** Reads the lists again each time the window regains focus, as after the game saved; returns the stop. */
export function watchWindowFocus(): () => void {
  const unlisten = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (!focused) return;
    void useOpenScreenStore.getState().load();
    void useOpenScreenStore.getState().rereadBackups();
  });
  return () => void unlisten.then((stop) => stop());
}

export const useOpenScreenStore = create<OpenScreenState>((set, get, screen) => ({
  ...INITIAL,
  ...backupActions(screen, rereadOpenScreen),

  select(key) {
    set({ selected: key });
  },

  setSheet(open) {
    set({ sheet: open });
  },

  setFilter(filter) {
    set({ filter });
    void listSavesToFilter();
  },

  setTab(tab) {
    set({ tab });
  },

  loadDetails(path, modified) {
    if (get().details[detailsKey(path, modified)] !== undefined) return Promise.resolve();
    putDetails({ path, modified }, { status: "loading" });
    return settingsReads.read([{ path, modified }]);
  },

  load() {
    if (reading) return reading;
    const mine = lists.next();
    listedDirs.clear();
    const { files, expanded } = get();
    const shown = expanded !== null ? files[expanded] : undefined;
    set({ files: shown && expanded ? { [expanded]: shown } : {}, fileErrors: {}, loadingDirs: [] });
    reading = read(mine).finally(() => {
      if (lists.is(mine)) reading = null;
    });
    return reading;
  },

  expand(dir) {
    set({ expanded: dir });
    return listSaves(dir);
  },

  collapse() {
    set({ expanded: null });
  },

  toggle(dir) {
    if (get().expanded === dir) {
      get().collapse();
      return Promise.resolve();
    }
    return get().expand(dir);
  },

  async open(path, mode, asPaint = false) {
    if (get().busy !== null) return;
    set({ busy: path, rowError: null });
    const outcome = await useFileSessionStore
      .getState()
      .openPath(path, mode, { asPaint, listings: get().scenarios })
      .finally(() => set({ busy: null }));
    if (outcome === "opened") {
      useLayoutStore.getState().hideOpenDialog();
      return;
    }
    if (outcome === "cancelled") return;
    const failed = useFileSessionStore.getState();
    // A refused open names no failure of its own.
    const message = failed.error ?? t("status.open.another_opening");
    const missing = failed.errorKind === "not_found" && !get().missing.includes(path);
    set({
      rowError: { path, message },
      missing: missing ? [...get().missing, path] : get().missing,
    });
  },

  forget(path) {
    useRecentsStore.getState().forget(path);
    set({ missing: get().missing.filter((p) => p !== path) });
  },

  clear() {
    useRecentsStore.getState().clear();
    set({ missing: [] });
  },
}));

/**
 * Both lists read for `mine`, each reporting its own failure, the recent documents whose files
 * are gone forgotten, and the open campaign read again, or the newest opened once it is gone; a
 * read a newer token overtook writes nothing.
 */
async function read(mine: number): Promise<void> {
  const { getState } = useOpenScreenStore;
  const setState = (state: Partial<OpenScreenState>) => {
    if (lists.is(mine)) useOpenScreenStore.setState(state);
  };
  const folders = chosenFolders();
  await Promise.all([
    ipc.listCampaigns(folders).then(
      (campaigns) =>
        setState({
          campaigns: [...campaigns].sort((a, b) => b.newest - a.newest),
          campaignsError: null,
        }),
      (e: unknown) => setState({ campaigns: [], campaignsError: ipc.errorMessage(e) }),
    ),
    ipc.listScenarios(folders).then(
      (listed) =>
        setState({
          scenarios: listed.scenarios,
          scenarioNotices: listed.diagnostics,
          scenariosError: null,
        }),
      (e: unknown) =>
        setState({ scenarios: [], scenarioNotices: [], scenariosError: ipc.errorMessage(e) }),
    ),
    forgetMissingRecents(mine),
  ]);
  if (!lists.is(mine)) return;
  const { campaigns, expanded } = getState();
  const open = campaigns?.find((c) => c.dir === expanded) ?? campaigns?.[0];
  if (open) await Promise.all([getState().expand(open.dir), listSavesToFilter()]);
  else setState({ expanded: null });
}

/**
 * Reads the saves of the campaign folder `dir` once per read of the lists, whether or not the
 * folder could be listed; the saves an earlier read found stay until these replace them.
 */
async function listSaves(dir: string): Promise<void> {
  const { getState: get, setState: set } = useOpenScreenStore;
  if (listedDirs.has(dir)) return;
  listedDirs.add(dir);
  set({ loadingDirs: [...get().loadingDirs, dir] });
  const mine = lists.current();
  try {
    const files = await ipc.listCampaignSaves(dir);
    if (!lists.is(mine)) return;
    const fileErrors = { ...get().fileErrors };
    delete fileErrors[dir];
    set({ files: { ...get().files, [dir]: byNewest(files) }, fileErrors });
  } catch (e) {
    if (!lists.is(mine)) return;
    set({ fileErrors: { ...get().fileErrors, [dir]: ipc.errorMessage(e) } });
  } finally {
    if (lists.is(mine)) set({ loadingDirs: get().loadingDirs.filter((d) => d !== dir) });
  }
}

/** The saves of each campaign the filter keeps by what is known of them before they are read. */
async function listSavesToFilter(): Promise<void> {
  const dirs = campaignsToRead(useOpenScreenStore.getState());
  await Promise.all(dirs.map(listSaves));
}

/**
 * Drops the recent documents whose files are gone, but for the open document's, whose backups
 * can put it back; a failed check leaves the list alone.
 */
async function forgetMissingRecents(mine: number): Promise<void> {
  const paths = useRecentsStore.getState().recents.map((r) => r.path);
  if (paths.length === 0) return;
  try {
    const { path: open } = useFileSessionStore.getState();
    const missing = await ipc.missingPaths(paths);
    const gone = missing.filter((path) => path !== open);
    if (lists.is(mine) && gone.length > 0) useRecentsStore.getState().forgetAll(gone);
  } catch {
    return;
  }
}

function byNewest(files: SaveFile[]): SaveFile[] {
  return [...files].sort((a, b) => b.modified - a.modified);
}
