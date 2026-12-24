import { useEffect } from "react";
import { create } from "zustand";
import { onGameDataChanged, onProgress } from "../api/events";
import * as ipc from "../api/ipc";
import type { GalaxyShapeView } from "../generated/GalaxyShapeView";
import type { GameDataChanged } from "../generated/GameDataChanged";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { SystemRadii } from "../generated/SystemRadii";
import { VANILLA_SYSTEM_RADII } from "../generated/constants";
import type { InitializerView } from "../generated/InitializerView";
import type { KindCount } from "../generated/KindCount";
import type { LGateModTouch } from "../generated/LGateModTouch";
import type { MapColor } from "../generated/MapColor";
import type { AmbientObjectView } from "../generated/AmbientObjectView";
import type { MegastructureView } from "../generated/MegastructureView";
import type { NameTemplate } from "../generated/NameTemplate";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { PlanetLandscapeChoice } from "../generated/PlanetLandscapeChoice";
import type { PlanetModelChoice } from "../generated/PlanetModelChoice";
import type { PrecursorView } from "../generated/PrecursorView";
import type { Progress } from "../generated/Progress";
import type { ScenarioBypasses } from "../generated/ScenarioBypasses";
import type { ScenarioOwners } from "../generated/ScenarioOwners";
import type { SpecialSystem } from "../generated/SpecialSystem";
import type { StarClassView } from "../generated/StarClassView";
import type { TerraformCandidateView } from "../generated/TerraformCandidateView";
import type { BypassView } from "../generated/BypassView";
import type { CountryTypeView } from "../generated/CountryTypeView";
import type { DepositView } from "../generated/DepositView";
import type { AuthorityView } from "../generated/AuthorityView";
import type { CivicView } from "../generated/CivicView";
import type { CouncilPositionView } from "../generated/CouncilPositionView";
import type { EthicView } from "../generated/EthicView";
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderTierView } from "../generated/LeaderTierView";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { FlagParts } from "../generated/FlagParts";
import type { ShipSizeView } from "../generated/ShipSizeView";
import type { SpeciesTraitView } from "../generated/SpeciesTraitView";
import type { StarbaseLevelView } from "../generated/StarbaseLevelView";
import type { StrategicResourceView } from "../generated/StrategicResourceView";
import { VANILLA_BODY_SCALES, type BodyScales } from "../lib/details/discs";
import type { Wording } from "../lib/i18n";
import type { LanguagePick } from "../lib/i18n/languages";
import { aboveModFolder, USER_DIR_REFUSED } from "../lib/userDir";
import { setMapNameFont } from "../lib/visual/mapFont";
import { clearTextures } from "../lib/visual/textures";
import { NAMES_BATCH } from "./batching";
import { useDetailsStore } from "./detailsStore";
import { useScriptsStore } from "./scriptsStore";
import { documentActions, NO_DOCUMENT } from "./gameDataStore.document";
import { countryNames, forgetNames, nameActions, nameKeys } from "./gameDataStore.names";
import { PREF_KEYS } from "./prefKeys";
import { useLanguageStore } from "./languageStore";
import { keyedReads, latest } from "./reads";
import { pathPref, prefField } from "./prefs";
import type { MessageRef } from "../lib/i18n";

export type GameDataStatus = "idle" | "loading" | "ready" | "error";

/** Whether game data is read at start: `ask` until the setup card is answered. */
export type AutoLoad = "ask" | "on" | "off";

/** What the launch screen shows: nothing yet, the setup card, or the app. */
export type Startup = "pending" | "setup" | "ready";

export interface GameDataState {
  status: GameDataStatus;
  summary: GameDataSummary | null;
  error: string | null;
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
  starClasses: Map<string, StarClassView>;
  mapColors: Map<string, MapColor>;
  /** The mod whose `flags/colors.txt` `mapColors` comes from; null for the game's own. */
  mapColorSource: string | null;
  /** Every emblem category and background a flag can use. */
  flagParts: FlagParts;
  planetClasses: Map<string, PlanetClassView>;
  /** Every precursor definition of the loaded game data, in definition order. */
  precursors: PrecursorView[];
  /** The keys of the ages a pre-FTL civilisation goes through, first to last. */
  preFtlAges: string[];
  /** Modifier → what terraforming a planet that has it needs. */
  terraformCandidates: Map<string, TerraformCandidateView>;
  deposits: Map<string, DepositView>;
  /** Bypass kind → its map icon frame, for the badge a bypass wears. */
  bypasses: Map<string, BypassView>;
  starbaseLevels: Map<string, StarbaseLevelView>;
  /** Megastructure type key → its models, offset and how it is sized. */
  megastructureTypes: Map<string, MegastructureView>;
  /** Ship size key → its `common/ship_sizes` icon, for the badge a fleet wears. */
  shipSizes: Map<string, ShipSizeView>;
  countryTypes: Map<string, CountryTypeView>;
  /** Every resource an empire can store, in definition order. */
  strategicResources: StrategicResourceView[];
  leaderClasses: Map<string, LeaderClassView>;
  leaderTraits: Map<string, LeaderTraitView>;
  speciesTraits: Map<string, SpeciesTraitView>;
  /** Every leader tier, in definition order, whose first is a new leader's. */
  leaderTiers: LeaderTierView[];
  /** Council seat type → its name and icon. */
  councilPositions: Map<string, CouncilPositionView>;
  /** Every ethic by key, in definition order. */
  ethics: Map<string, EthicView>;
  authorities: Map<string, AuthorityView>;
  /** Every civic and origin by key, in definition order. */
  civics: Map<string, CivicView>;
  /** Every loaded mod file that could change the L-Cluster outcome. */
  lgateMods: LGateModTouch[];
  /** Every solar system initializer, read on first use; `null` until then. */
  initializers: InitializerView[] | null;
  /** True while that first read is in flight, so it happens once. */
  initializersPending: boolean;
  /** Every galaxy shape a scenario can list itself under, read on first use; `null` until then. */
  galaxyShapes: GalaxyShapeView[] | null;
  galaxyShapesPending: boolean;
  /** Every model a planet's page offers, read on first use; `null` until then. */
  planetModels: PlanetModelChoice[] | null;
  planetModelsPending: boolean;
  /** Every landscape a body's page offers, read on first use; `null` until then. */
  planetLandscapes: PlanetLandscapeChoice[] | null;
  planetLandscapesPending: boolean;
  /** Every ambient object by key, with its portrait, read on first use; `null` until then. */
  ambientObjects: Map<string, AmbientObjectView> | null;
  ambientObjectsPending: boolean;
  /** Why the last read of the ambient objects failed; null before one fails and while one is out. */
  ambientObjectsError: string | null;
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
  /** Reads the initializers once per loaded game data; a no-op without it. */
  loadInitializers(): Promise<void>;
  /** Reads the galaxy shapes once per loaded game data; a no-op without it. */
  loadGalaxyShapes(): Promise<void>;
  /** Reads the planet models once per loaded game data; a no-op without it. */
  loadPlanetModels(): Promise<void>;
  /** Reads the landscapes once per loaded game data; a no-op without it. */
  loadPlanetLandscapes(): Promise<void>;
  /** Reads the ambient objects once per loaded game data; a no-op without it. */
  loadAmbientObjects(): Promise<void>;
  /** Re-classifies the open save's systems; a no-op without an open save, or once `alive` says no. */
  refreshSpecial(alive?: () => boolean): Promise<void>;
  /** Re-reads the scenario's scripted ownership and bypasses; a no-op without a document. */
  refreshScenarioOwners(alive?: () => boolean): Promise<void>;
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
  progress: null,
  names: new Map<string, string>(),
  texts: new Map<string, string>(),
  starClasses: new Map<string, StarClassView>(),
  mapColors: new Map<string, MapColor>(),
  mapColorSource: null as string | null,
  flagParts: { emblems: [], backgrounds: [] } as FlagParts,
  planetClasses: new Map<string, PlanetClassView>(),
  precursors: [] as PrecursorView[],
  preFtlAges: [] as string[],
  terraformCandidates: new Map<string, TerraformCandidateView>(),
  deposits: new Map<string, DepositView>(),
  bypasses: new Map<string, BypassView>(),
  starbaseLevels: new Map<string, StarbaseLevelView>(),
  megastructureTypes: new Map<string, MegastructureView>(),
  shipSizes: new Map<string, ShipSizeView>(),
  countryTypes: new Map<string, CountryTypeView>(),
  strategicResources: [] as StrategicResourceView[],
  leaderClasses: new Map<string, LeaderClassView>(),
  leaderTraits: new Map<string, LeaderTraitView>(),
  speciesTraits: new Map<string, SpeciesTraitView>(),
  leaderTiers: [] as LeaderTierView[],
  councilPositions: new Map<string, CouncilPositionView>(),
  ethics: new Map<string, EthicView>(),
  authorities: new Map<string, AuthorityView>(),
  civics: new Map<string, CivicView>(),
  lgateMods: [] as LGateModTouch[],
  initializers: null as InitializerView[] | null,
  initializersPending: false,
  galaxyShapes: null as GalaxyShapeView[] | null,
  galaxyShapesPending: false,
  planetModels: null as PlanetModelChoice[] | null,
  planetModelsPending: false,
  planetLandscapes: null as PlanetLandscapeChoice[] | null,
  planetLandscapesPending: false,
  ambientObjects: null as Map<string, AmbientObjectView> | null,
  ambientObjectsPending: false,
  ambientObjectsError: null as string | null,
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

/** The lists read on first use, as they stand until then. */
const FRESH_DATA = {
  initializers: null,
  initializersPending: false,
  galaxyShapes: null,
  galaxyShapesPending: false,
  planetModels: null,
  planetModelsPending: false,
  planetLandscapes: null,
  planetLandscapesPending: false,
  ambientObjects: null,
  ambientObjectsPending: false,
  ambientObjectsError: null,
};

/** The registry a scenario saved into `map/setup_scenarios` rebuilds, which only the galaxy reads. */
const GALAXY_OPTIONS = "galaxy_options";

const GALAXY_DATA = { galaxyShapes: null, galaxyShapesPending: false };

/** The registry of models, sprites and the textures they name. */
const GRAPHICS = "graphics";

export function loadedNow(): string {
  const { status, version } = useGameDataStore.getState();
  return `${status}/${version}`;
}

const textReads = keyedReads((keys: string[]) => ipc.getGameTexts(keys), {
  scope: loadedNow,
  batch: NAMES_BATCH,
  answered(keys, resolved) {
    const texts = new Map(useGameDataStore.getState().texts);
    for (const key of keys) texts.set(key, resolved[key] ?? "");
    useGameDataStore.setState({ texts });
  },
  failed: (_keys, message) => useGameDataStore.setState({ error: message }),
});

function forgetTexts(): Map<string, string> {
  textReads.clear();
  return new Map();
}

/**
 * The fields game data that has just landed starts from, with the details and scripts read from
 * what it replaces dropped.
 */
function freshData(): typeof FRESH_DATA & {
  names: Map<string, string>;
  texts: Map<string, string>;
} {
  useDetailsStore.getState().clear();
  useScriptsStore.getState().clear();
  return { ...FRESH_DATA, names: forgetNames(), texts: forgetTexts() };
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
    abandonTail();
    set({ status: "loading", error: null, progress: null, userDirRefusal: null });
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
      set({
        status: "ready",
        summary,
        progress: null,
        ...freshData(),
        language: summary.language,
        version: summary.generation,
        watching: summary.watch.watching,
        autoReloadPaused: summary.watch.paused,
        watchReason: summary.watch.reason,
        hotFile: null,
        hotCount: 0,
      });
      watchChanges();
      clearTextures();
      void refreshMapFont();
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
    abandonTail();
    try {
      const summary = await ipc.gameDataSummary();
      if (summary === null || get().status !== "idle") return;
      set({
        status: "ready",
        summary,
        ...freshData(),
        language: summary.language,
        version: summary.generation,
        watching: summary.watch.watching,
        autoReloadPaused: summary.watch.paused,
        watchReason: summary.watch.reason,
      });
      watchChanges();
      clearTextures();
      void refreshMapFont();
      await refetch(claimTail());
    } catch (e) {
      set({ ...unloaded(), status: "error", error: ipc.errorMessage(e) });
    }
    await loadForLanguage();
  },

  async unload() {
    abandonTail();
    await dropChanges();
    try {
      await ipc.unloadGameData();
      set({ ...unloaded() });
    } catch (e) {
      set({ ...unloaded(), error: ipc.errorMessage(e) });
    }
    clearTextures();
    void setMapNameFont(null);
    useDetailsStore.getState().clear();
    useScriptsStore.getState().clear();
    await get().refreshSpecial();
    await get().refreshScenarioOwners();
  },

  async resumeAutoReload() {
    try {
      await ipc.resumeAutoReload();
    } catch (e) {
      set({ error: ipc.errorMessage(e) });
    }
  },

  loadInitializers() {
    return readOnce("initializers", ipc.getInitializers, (initializers) => ({ initializers }));
  },

  loadGalaxyShapes() {
    return readOnce("galaxyShapes", ipc.getGalaxyShapes, (galaxyShapes) => ({ galaxyShapes }));
  },

  loadPlanetModels() {
    return readOnce("planetModels", ipc.getPlanetModels, (planetModels) => ({ planetModels }));
  },

  loadPlanetLandscapes() {
    return readOnce("planetLandscapes", ipc.getPlanetLandscapes, (planetLandscapes) => ({
      planetLandscapes,
    }));
  },

  loadAmbientObjects() {
    return readOnce(
      "ambientObjects",
      ipc.getAmbientObjectTypes,
      (views) => ({ ambientObjects: new Map(views.map((v) => [v.key, v])) }),
      (ambientObjectsError) => ({ ambientObjectsError }),
    );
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
  const loaded = useGameDataStore((s) => `${s.status}/${s.version}`);
  const list = keys.filter(Boolean).join("|");
  useEffect(() => {
    if (list !== "") void useGameDataStore.getState().fetchTexts(list.split("|"));
  }, [list, loaded]);
  return (key) => texts.get(key) || fallback(key);
}

/** The lists the game data reads on first use. */
type FirstUse =
  "initializers" | "galaxyShapes" | "planetModels" | "planetLandscapes" | "ambientObjects";

/** Marks each list's first read as out or back. */
const PENDING: Record<FirstUse, (pending: boolean) => Partial<GameDataState>> = {
  initializers: (initializersPending) => ({ initializersPending }),
  galaxyShapes: (galaxyShapesPending) => ({ galaxyShapesPending }),
  planetModels: (planetModelsPending) => ({ planetModelsPending }),
  planetLandscapes: (planetLandscapesPending) => ({ planetLandscapesPending }),
  ambientObjects: (ambientObjectsPending) => ({ ambientObjectsPending }),
};

/**
 * Reads `list` once for the game data loaded now, and lands it with `land`; a failure lands its
 * message with `failed` too, where given, which takes null when the list is asked again. A reply that comes back after
 * the game data was reloaded, rebuilt or unloaded is dropped: whatever moved it on has already put
 * the list back to unread.
 */
async function readOnce<T>(
  list: FirstUse,
  read: () => Promise<T>,
  land: (value: T) => Partial<GameDataState>,
  failed?: (message: string | null) => Partial<GameDataState>,
): Promise<void> {
  const store = useGameDataStore;
  const asked = store.getState();
  if (asked.status !== "ready" || asked[list] !== null || asked[`${list}Pending`]) return;
  const current = () => {
    const now = store.getState();
    return now.version === asked.version && now.status === "ready";
  };
  store.setState({ ...PENDING[list](true), ...failed?.(null) });
  try {
    const value = await read();
    if (current()) store.setState({ ...PENDING[list](false), ...land(value) });
  } catch (e) {
    const error = ipc.errorMessage(e);
    if (current()) store.setState({ ...PENDING[list](false), error, ...failed?.(error) });
  }
}

/** The one subscription to the watcher's events, held while game data is loaded. */
let changes: Promise<() => void> | null = null;

/** The game's map font for empire names, or the fallback when the install gives none. */
async function refreshMapFont(): Promise<void> {
  const font = await ipc.getMapFont().catch(() => null);
  await setMapNameFont(font);
}

function watchChanges(): void {
  changes ??= onGameDataChanged((changed) => void gameDataChanged(changed)).catch((e: unknown) => {
    changes = null;
    useGameDataStore.setState({ error: ipc.errorMessage(e) });
    return () => undefined;
  });
}

async function dropChanges(): Promise<void> {
  const held = changes;
  changes = null;
  try {
    (await held)?.();
  } catch {
    return;
  }
}

/** The refetch that may still write. A newer one, or the game data changing hands, abandons it. */
const tail = latest();

/** Claims the tail for this refetch; its answer asks whether it is still the one that counts. */
function claimTail(): () => boolean {
  const mine = tail.next();
  return () => tail.is(mine) && useGameDataStore.getState().status === "ready";
}

function abandonTail(): void {
  tail.next();
}

/**
 * A rebuilt registry, or the watcher pausing or resuming. A rebuild makes stale everything a
 * fresh load reads. The textures go only when the rebuild names `graphics`, so the map does not
 * flash on a script edit.
 */
async function gameDataChanged(changed: GameDataChanged): Promise<void> {
  const seen = useGameDataStore.getState().version;
  useGameDataStore.setState({
    version: Math.max(seen, changed.version),
    watching: changed.watch.watching,
    autoReloadPaused: changed.watch.paused,
    watchReason: changed.watch.reason,
    hotFile: changed.hot_file,
    hotCount: changed.hot_count,
  });
  if (changed.registries.length === 0 || changed.version <= seen) return;
  const alive = claimTail();
  if (!alive()) return;
  try {
    const summary = await ipc.gameDataSummary();
    if (!alive()) return;
    if (changed.registries.every((r) => r === GALAXY_OPTIONS)) {
      useGameDataStore.setState(summary === null ? GALAXY_DATA : { summary, ...GALAXY_DATA });
      return;
    }
    const fresh = freshData();
    useGameDataStore.setState(summary === null ? fresh : { summary, ...fresh });
    if (changed.registries.includes(GRAPHICS)) clearTextures();
    await refetch(alive);
  } catch (e) {
    if (alive()) useGameDataStore.setState({ error: ipc.errorMessage(e) });
  }
}

/** Reads everything the game data answers for the open document again, until `alive` says no. */
async function refetch(alive: () => boolean): Promise<void> {
  const state = () => useGameDataStore.getState();
  await loadRegistries(alive);
  if (!alive()) return;
  await state().refreshSpecial(alive);
  if (!alive()) return;
  await state().refreshScenarioOwners(alive);
  if (!alive()) return;
  await state().fetchNames(nameKeys(state()));
  if (!alive()) return;
  await state().resolveNames(countryNames(), alive);
}

async function loadRegistries(alive?: () => boolean): Promise<void> {
  const [
    starClasses,
    mapColors,
    mapColorSource,
    flagParts,
    planetClasses,
    precursors,
    preFtlAges,
    terraformCandidates,
    deposits,
    bypasses,
    starbaseLevels,
    megastructureTypes,
    shipSizes,
    countryTypes,
    strategicResources,
    leaderClasses,
    leaderTraits,
    speciesTraits,
    leaderTiers,
    councilPositions,
    ethics,
    authorities,
    civics,
    lgateMods,
  ] = await Promise.all([
    ipc.getStarClasses(),
    ipc.getMapColors(),
    ipc.getMapColorSource(),
    ipc.getFlagParts(),
    ipc.getPlanetClasses(),
    ipc.getPrecursors(),
    ipc.getPreFtlAges(),
    ipc.getTerraformCandidates(),
    ipc.getDeposits(),
    ipc.getBypasses(),
    ipc.getStarbaseLevels(),
    ipc.getMegastructureTypes(),
    ipc.getShipSizes(),
    ipc.getCountryTypes(),
    ipc.getStrategicResources(),
    ipc.getLeaderClasses(),
    ipc.getLeaderTraits(),
    ipc.getSpeciesTraits(),
    ipc.getLeaderTiers(),
    ipc.getCouncilPositions(),
    ipc.getEthics(),
    ipc.getAuthorities(),
    ipc.getCivics(),
    ipc.getLgateOutcomeMods(),
  ]);
  if (alive?.() === false) return;
  useGameDataStore.setState({
    starClasses: new Map(starClasses.map((c) => [c.key, c])),
    mapColors: new Map(mapColors.map((c) => [c.name, c])),
    mapColorSource,
    flagParts,
    planetClasses: new Map(planetClasses.map((c) => [c.key, c])),
    precursors,
    preFtlAges,
    terraformCandidates: new Map(terraformCandidates.map((c) => [c.modifier, c])),
    deposits: new Map(deposits.map((d) => [d.key, d])),
    bypasses: new Map(bypasses.map((b) => [b.key, b])),
    starbaseLevels: new Map(starbaseLevels.map((l) => [l.key, l])),
    megastructureTypes: new Map(megastructureTypes.map((t) => [t.key, t])),
    shipSizes: new Map(shipSizes.map((s) => [s.key, s])),
    countryTypes: new Map(countryTypes.map((t) => [t.name, t])),
    strategicResources,
    leaderClasses: new Map(leaderClasses.map((c) => [c.key, c])),
    leaderTraits: new Map(leaderTraits.map((t) => [t.key, t])),
    speciesTraits: new Map(speciesTraits.map((t) => [t.key, t])),
    leaderTiers,
    councilPositions: new Map(councilPositions.map((c) => [c.key, c])),
    ethics: new Map(ethics.map((e) => [e.key, e])),
    authorities: new Map(authorities.map((a) => [a.key, a])),
    civics: new Map(civics.map((c) => [c.key, c])),
    lgateMods,
  });
  await useDetailsStore.getState().loadResourceIcons();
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
