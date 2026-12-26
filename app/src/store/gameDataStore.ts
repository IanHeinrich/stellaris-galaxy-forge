import { useEffect } from "react";
import { create } from "zustand";
import { onProgress } from "../api/events";
import * as ipc from "../api/ipc";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { SystemRadii } from "../generated/SystemRadii";
import { VANILLA_SYSTEM_RADII } from "../generated/constants";
import type { KindCount } from "../generated/KindCount";
import type { NameTemplate } from "../generated/NameTemplate";
import type { Progress } from "../generated/Progress";
import type { ScenarioBypasses } from "../generated/ScenarioBypasses";
import type { ScenarioOwners } from "../generated/ScenarioOwners";
import type { SpecialSystem } from "../generated/SpecialSystem";
import { VANILLA_BODY_SCALES, type BodyScales } from "../lib/details/discs";
import type { Wording } from "../lib/i18n";
import type { LanguagePick } from "../lib/i18n/languages";
import { aboveModFolder, USER_DIR_REFUSED } from "../lib/userDir";
import { setMapNameFont } from "../lib/visual/mapFont";
import { clearTextures } from "../lib/visual/textures";
import { NAMES_BATCH } from "./batching";
import { useDetailsStore } from "./detailsStore";
import {
  adopt,
  claimTail,
  dropChanges,
  noteRead,
  noteUnread,
  refetch,
  startLoad,
  type GameDataPart,
  type Problem,
} from "./gameDataStore.changes";
import { documentActions, NO_DOCUMENT } from "./gameDataStore.document";
import { forgetNames, nameActions } from "./gameDataStore.names";
import { PREF_KEYS } from "./prefKeys";
import { useLanguageStore } from "./languageStore";
import { keyedReads, latest } from "./reads";
import { pathPref, prefField } from "./prefs";
import type { MessageRef } from "../lib/i18n";
import { failed, WAITING } from "../lib/read";
import {
  NO_REGISTRIES,
  readFirstUse,
  UNREAD,
  type FirstUse,
  type FirstUseRegistries,
  type LoadedRegistries,
} from "./gameDataStore.registries";

export type GameDataStatus = "idle" | "loading" | "ready" | "error";

/** Whether game data is read at start: `ask` until the setup card is answered. */
export type AutoLoad = "ask" | "on" | "off";

/** What the launch screen shows: nothing yet, the setup card, or the app. */
export type Startup = "pending" | "setup" | "ready";

export interface GameDataState extends LoadedRegistries, FirstUseRegistries {
  status: GameDataStatus;
  summary: GameDataSummary | null;
  /** Why the game data couldn't be loaded or unloaded. */
  error: string | null;
  /** What couldn't be read of the game data since it loaded, each until it is. */
  problems: ReadonlyMap<GameDataPart, Problem>;
  progress: Progress | null;
  /** The open save's special systems by id, classified with game data when it is loaded. */
  special: Map<number, SpecialSystem>;
  /** True while the classification of the open save is being fetched. */
  specialPending: boolean;
  counts: KindCount[];
  specialWithGameData: boolean;
  /** Who owns each scenario system at generation; null on a save or without game data. */
  scenarioOwners: ScenarioOwners | null;
  /** True while that reading is in flight. */
  scenarioOwnersPending: boolean;
  /** The bypasses a scenario's game data places; null on a save or without game data. */
  scenarioBypasses: ScenarioBypasses | null;
  /** What the UI shows a name as, by localisation key or by [`templateKey`]. */
  names: Map<string, string>;
  /** Localised game texts by key with their `£icon£` and `§Y…§!` markup kept, for `GameText`. */
  texts: Map<string, string>;
  autoLoad: AutoLoad;
  startup: Startup;
  /** The load `start` kicked off, the one the start screen covers. */
  startupLoad: boolean;
  /** The install the user chose, remembered across launches; `null` to discover one. */
  installPath: string | null;
  /** The user folder the user chose, remembered across launches; undefined to find one. */
  userDir: string | undefined;
  /** Why the last folder chosen as the user folder was refused; null when none was. */
  userDirRefusal: Wording | null;
  /** The localisation folder the loaded game data's names were read from; null without game data. */
  language: string | null;
  /** The backend's generation: one per load, unload and accepted rebuild. */
  version: number;
  /** Roots the auto-reload watcher holds; `0` when it is not running. */
  watching: number;
  /** True while the breaker holds auto-reload off. */
  autoReloadPaused: boolean;
  /** Why auto-reload is doing less than its whole job; `null` when it is doing all of it. */
  watchReason: MessageRef | null;
  /** The file that tripped the breaker. */
  hotFile: string | null;
  /** How often that file changed inside the breaker's window; `0` when nothing tripped it. */
  hotCount: number;

  /** Reads the preference and, with it on, the game data; decides the launch screen. */
  start(): Promise<void>;
  /** Answers the setup card: stores the preference and starts the load it asks for. */
  continueSetup(autoLoad: boolean): Promise<void>;
  setAutoLoad(autoLoad: AutoLoad): void;
  setInstallPath(path: string): void;
  /**
   * Takes `path` as the user folder when it holds mods, a playset or saves, and refuses it
   * otherwise; game data that is loaded or failed is loaded again with it.
   */
  chooseUserDir(path: string): Promise<void>;
  /** Forgets the chosen user folder; game data that is loaded or failed is loaded again without it. */
  forgetUserDir(): Promise<void>;
  /**
   * Takes `pick` as the player's language, null to follow Stellaris; game data that is loaded in
   * another language is loaded again in this one.
   */
  chooseLanguage(pick: LanguagePick | null): Promise<void>;
  /**
   * Loads from `installPath`, the remembered one, or the discovered install. An `installPath` given
   * while a load is out is loaded once that one ends.
   */
  load(installPath?: string): Promise<void>;
  /** Adopts game data the backend already holds, as after a page reload. */
  sync(): Promise<void>;
  unload(): Promise<void>;
  /** Starts the watcher again after the breaker paused it. */
  resumeAutoReload(): Promise<void>;
  /**
   * Reads the registry `name` once per loaded game data, and again after a read that failed; a
   * no-op without game data. Resolves once the read it started has landed.
   */
  request(name: FirstUse): Promise<void>;
  /** Re-classifies the open save's systems; a no-op without an open save. */
  refreshSpecial(): Promise<void>;
  /** Re-reads the scenario's scripted ownership and bypasses; a no-op without a document. */
  refreshScenarioOwners(): Promise<void>;
  /**
   * Resolves the keys not yet known, in batches. A key the install has no name for stays out of
   * `names` and is not asked for again until game data is reloaded. A no-op without game data.
   */
  fetchNames(keys: string[]): Promise<void>;
  /**
   * Resolves the texts not yet known, in batches; a key the install has no text for is cached as
   * empty, and a key whose read failed is asked again next time. A no-op without game data.
   */
  fetchTexts(keys: string[]): Promise<void>;
  /** Resolves the templates not yet known, in batches; stops once `alive` says no. */
  resolveNames(names: NameTemplate[], alive?: () => boolean): Promise<void>;
  /** Asks for one template's text, with every other asked for on the same tick. */
  requestName(name: NameTemplate): void;
  /** Resolves once the initial scenario owners pass has settled; special and names stay fire-and-forget. */
  onDocumentOpened(): Promise<void>;
  onDocumentClosed(): void;
  displayNameOf(key: string): string | undefined;
}

const UNLOADED = {
  status: "idle" as GameDataStatus,
  summary: null,
  error: null,
  problems: new Map<GameDataPart, Problem>(),
  progress: null,
  names: new Map<string, string>(),
  texts: new Map<string, string>(),
  ...NO_REGISTRIES,
  ...UNREAD,
  scenarioOwners: null as ScenarioOwners | null,
  scenarioOwnersPending: false,
  scenarioBypasses: null as ScenarioBypasses | null,
  language: null as string | null,
  version: 0,
  watching: 0,
  autoReloadPaused: false,
  watchReason: null as MessageRef | null,
  hotFile: null as string | null,
  hotCount: 0,
};

/** Whether there is game data to answer from: loaded, or loaded before and being read again. */
export function hasGameData({ status, summary }: GameDataState): boolean {
  return status === "ready" || (status === "loading" && summary !== null);
}

export function loadedNow(): string {
  const { status, version } = useGameDataStore.getState();
  return `${status}/${version}`;
}

/** `loadedNow` for a component, whose effect asks again for what a change of the game data dropped. */
export function useLoadedNow(): string {
  return useGameDataStore((s) => `${s.status}/${s.version}`);
}

const textReads = keyedReads((keys: string[]) => ipc.getGameTexts(keys), {
  scope: loadedNow,
  batch: NAMES_BATCH,
  answered(keys, resolved) {
    const texts = new Map(useGameDataStore.getState().texts);
    for (const key of keys) texts.set(key, resolved[key] ?? "");
    useGameDataStore.setState({ texts });
    noteRead("texts", keys);
  },
  failed: (keys, message) => noteUnread("texts", message, keys),
});

/** A reply that comes back after the game data changed is dropped, its field by then unread again. */
const firstReads = keyedReads(([name]: FirstUse[]) => readFirstUse(name), {
  scope: loadedNow,
  batch: 1,
  answered: (_names, field) => useGameDataStore.setState(field),
  failed: ([name], message) => useGameDataStore.setState({ [name]: failed(message) }),
});

function forgetTexts(): Map<string, string> {
  textReads.clear();
  return new Map();
}

/**
 * The fields game data that has just landed starts from, with the details read from what it
 * replaces to be read again.
 */
export function freshData(): Pick<GameDataState, "names" | "texts"> {
  useDetailsStore.getState().invalidateAll();
  return { names: forgetNames(), texts: forgetTexts() };
}

function unloaded(): typeof UNLOADED {
  return { ...UNLOADED, names: forgetNames(), texts: forgetTexts() };
}

function isAutoLoad(value: unknown): value is AutoLoad {
  return value === "ask" || value === "on" || value === "off";
}

const AUTO_LOAD = prefField<AutoLoad>(PREF_KEYS.autoLoad, "ask", isAutoLoad);
const INSTALL_PATH = pathPref(PREF_KEYS.installPath);
const USER_DIR = pathPref(PREF_KEYS.userDir);

/** The latest choice of user folder, so a slow check of an earlier pick lands nowhere. */
const userDirPicks = latest();

/** The install the user picked while a load was out, which is loaded next. */
let pickedMeanwhile: string | null = null;

export const useGameDataStore = create<GameDataState>((set, get) => ({
  ...UNLOADED,
  ...NO_DOCUMENT,
  autoLoad: "ask",
  startup: "pending",
  startupLoad: false,
  installPath: INSTALL_PATH.read() ?? null,
  userDir: USER_DIR.read(),
  userDirRefusal: null,

  async start() {
    await readStellaris();
    const autoLoad = AUTO_LOAD.read();
    set({ autoLoad });
    await get().sync();
    if (autoLoad === "ask") {
      set({ startup: "setup" });
      return;
    }
    const startupLoad = autoLoad === "on" && get().status === "idle";
    set({ startup: "ready", startupLoad });
    if (startupLoad) {
      await get().load();
      set({ startupLoad: false });
    }
  },

  async continueSetup(autoLoad) {
    get().setAutoLoad(autoLoad ? "on" : "off");
    set({ startup: "ready" });
    if (autoLoad && get().status !== "ready") await get().load();
    else rememberChosenUserDir();
  },

  setAutoLoad(autoLoad) {
    AUTO_LOAD.save(autoLoad);
    set({ autoLoad });
  },

  setInstallPath(path) {
    INSTALL_PATH.save(path);
    set({ installPath: path });
  },

  async chooseUserDir(path) {
    const mine = userDirPicks.next();
    let userDir: string | null;
    try {
      userDir = await userDirAt(path);
    } catch (e) {
      if (userDirPicks.is(mine)) set({ userDirRefusal: { text: ipc.errorMessage(e) } });
      return;
    }
    if (!userDirPicks.is(mine)) return;
    if (userDir === null) {
      set({ userDirRefusal: { label: USER_DIR_REFUSED } });
      return;
    }
    set({ userDir, userDirRefusal: null });
    await loadForUserDir();
  },

  async forgetUserDir() {
    userDirPicks.next();
    USER_DIR.forget();
    set({ userDir: undefined, userDirRefusal: null });
    await loadForUserDir();
  },

  async chooseLanguage(pick) {
    useLanguageStore.getState().choose(pick);
    await loadForLanguage();
  },

  async load(installPath) {
    if (get().status === "loading") {
      if (installPath !== undefined) pickedMeanwhile = installPath;
      return;
    }
    pickedMeanwhile = null;
    const mine = startLoad();
    const { problems } = UNLOADED;
    set({ status: "loading", error: null, problems, progress: null, userDirRefusal: null });
    let unlisten: (() => void) | null = null;
    let asked: string | null = null;
    try {
      unlisten = await onProgress((progress) => {
        if (get().status === "loading") set({ progress });
      });
      const { userDir } = get();
      const install = installPath ?? INSTALL_PATH.read();
      asked = await useLanguageStore.getState().readStellaris(install, userDir);
      const summary = await ipc.loadGameData(install, userDir, asked);
      if (installPath !== undefined) get().setInstallPath(installPath);
      if (userDir !== undefined && get().userDir === userDir) USER_DIR.save(userDir);
      if (!(await adopt(summary, mine))) return;
      if (pickedMeanwhile === null) await refetch(claimTail());
    } catch (e) {
      set({ ...unloaded(), status: "error", error: ipc.errorMessage(e) });
    } finally {
      unlisten?.();
    }
    const picked = pickedMeanwhile;
    if (picked !== null && get().status !== "loading") return get().load(picked);
    // Compared with what was asked rather than what was loaded, so an answer naming the language
    // otherwise can't load again and again.
    const chosen = useLanguageStore.getState().language;
    if (get().status === "ready" && asked !== null && asked !== chosen) await get().load();
  },

  async sync() {
    if (get().status !== "idle") return;
    try {
      const summary = await ipc.gameDataSummary();
      if (summary === null || get().status !== "idle") return;
      const mine = startLoad();
      set({ status: "loading" });
      if (!(await adopt(summary, mine))) return;
      await refetch(claimTail());
    } catch (e) {
      set({ ...unloaded(), status: "error", error: ipc.errorMessage(e) });
    }
    await loadForLanguage();
  },

  async unload() {
    startLoad();
    await dropChanges();
    try {
      await ipc.unloadGameData();
      set({ ...unloaded() });
    } catch (e) {
      set({ ...unloaded(), error: ipc.errorMessage(e) });
    }
    clearTextures();
    void setMapNameFont(null);
    useDetailsStore.getState().invalidateAll();
    await get().refreshSpecial();
    await get().refreshScenarioOwners();
  },

  async resumeAutoReload() {
    try {
      await ipc.resumeAutoReload();
      noteRead("resume");
    } catch (e) {
      noteUnread("resume", ipc.errorMessage(e));
    }
  },

  async request(name) {
    if (get().status !== "ready" || get()[name].kind === "ready") return;
    if (firstReads.asked(name)) return;
    const landed = firstReads.read([name]);
    if (get()[name].kind === "failed") set({ [name]: WAITING });
    await landed;
  },

  ...documentActions(set, get),
  ...nameActions(set, get),

  async fetchTexts(keys) {
    const { status, texts } = get();
    if (status !== "ready") return;
    await textReads.read(keys.filter((key) => key !== "" && !texts.has(key)));
  },
}));

/**
 * The game texts for `keys` as the game writes them, markup kept, asking for any not yet fetched
 * and again when game data is reloaded. A key with no text reads as `fallback` makes it, empty by
 * default.
 */
export function useGameTexts(
  keys: readonly string[],
  fallback: (key: string) => string = () => "",
): (key: string) => string {
  const texts = useGameDataStore((s) => s.texts);
  const loaded = useLoadedNow();
  const list = keys.filter(Boolean).join("|");
  useEffect(() => {
    if (list !== "") void useGameDataStore.getState().fetchTexts(list.split("|"));
  }, [list, loaded]);
  return (key) => texts.get(key) || fallback(key);
}

/**
 * After the user folder changes, loads game data that is loaded or failed again; with no load to
 * come, as when game data is off, the chosen folder is remembered as it stands.
 */
async function loadForUserDir(): Promise<void> {
  const { status, startup, load } = useGameDataStore.getState();
  if (status === "ready" || status === "error") return load();
  void readStellaris().then(loadForLanguage);
  if (status === "idle" && startup === "ready") rememberChosenUserDir();
}

/** Reads the language Stellaris is set to, for the install and user folder a load would use. */
async function readStellaris(): Promise<void> {
  const { userDir } = useGameDataStore.getState();
  await useLanguageStore.getState().readStellaris(INSTALL_PATH.read(), userDir);
}

/**
 * Loads game data again when it is loaded in a language other than the one chosen now, as after
 * the player picks another, or picks one while a load is on its way.
 */
async function loadForLanguage(): Promise<void> {
  const { status, language, load } = useGameDataStore.getState();
  if (status === "ready" && language !== useLanguageStore.getState().language) await load();
}

/** `path` when it holds mods, a playset or saves, else the folder above it when `path` is its `mod` folder. */
async function userDirAt(path: string): Promise<string | null> {
  if (await ipc.isUserDir(path)) return path;
  const above = aboveModFolder(path);
  return above !== null && (await ipc.isUserDir(above)) ? above : null;
}

function rememberChosenUserDir(): void {
  const { userDir } = useGameDataStore.getState();
  if (userDir !== undefined) USER_DIR.save(userDir);
}

/** The install and user folder the user chose, for the commands that read the user folder. */
export function chosenFolders(): ipc.ChosenFolders {
  const { installPath, userDir } = useGameDataStore.getState();
  return { installPath: installPath ?? undefined, userDir };
}

/** How the install sizes a system, or how vanilla does before game data loads. */
export function systemRadiiOf(s: { summary: GameDataSummary | null }): SystemRadii {
  return s.summary?.system_radii ?? VANILLA_SYSTEM_RADII;
}

/** The install's body scales, or the vanilla ones before game data loads. */
export function bodyScalesOf(s: { summary: GameDataSummary | null }): BodyScales {
  return s.summary?.border ?? VANILLA_BODY_SCALES;
}
