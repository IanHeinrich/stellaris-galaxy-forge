/**
 * How loaded game data lands and keeps up with the files behind it: its registries, the watcher's
 * changes, and what the open document is read again for after either.
 */
import { onGameDataChanged } from "../api/events";
import * as ipc from "../api/ipc";
import type { GameDataChanged } from "../generated/GameDataChanged";
import type { GameDataSummary } from "../generated/GameDataSummary";
import { setMapNameFont } from "../lib/visual/mapFont";
import { clearTextures } from "../lib/visual/textures";
import { useDetailsStore } from "./detailsStore";
import { freshData, useGameDataStore } from "./gameDataStore";
import { countryNames, nameKeys } from "./gameDataStore.names";
import { readLoaded, UNREAD, type LoadedRegistries } from "./gameDataStore.registries";
import { latest } from "./reads";

/** The registry a scenario saved into `map/setup_scenarios` rebuilds, which only the galaxy reads. */
const GALAXY_OPTIONS = "galaxy_options";

const GALAXY_DATA = { galaxyShapes: UNREAD.galaxyShapes };

/** The registry of models, sprites and the textures they name. */
const GRAPHICS = "graphics";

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

export async function dropChanges(): Promise<void> {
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
export function claimTail(): () => boolean {
  const mine = tail.next();
  return () => tail.is(mine) && useGameDataStore.getState().status === "ready";
}

/** The changes that came while a load was reading the registries, which are looked at once it ends. */
let changedMeanwhile: GameDataChanged[] = [];

/** Abandons whatever still reads the game data before this load or unload, and answers the load's token. */
export function startLoad(): number {
  changedMeanwhile = [];
  return tail.next();
}

/**
 * Takes the game data `summary` tells of, once its registries are read, so it is never ready with
 * them empty; false when a later load or an unload has taken the tail from `mine` by then.
 */
export async function adopt(summary: GameDataSummary, mine: number): Promise<boolean> {
  watchChanges();
  let registries: LoadedRegistries;
  try {
    registries = await readLoaded();
  } catch (e) {
    if (!tail.is(mine)) return false;
    throw e;
  }
  if (!tail.is(mine)) return false;
  useGameDataStore.setState({
    status: "ready",
    summary,
    progress: null,
    ...freshData(),
    ...registries,
    language: summary.language,
    version: summary.generation,
    watching: summary.watch.watching,
    autoReloadPaused: summary.watch.paused,
    watchReason: summary.watch.reason,
    hotFile: null,
    hotCount: 0,
  });
  clearTextures();
  void refreshMapFont();
  return true;
}

/**
 * A rebuilt registry, or the watcher pausing or resuming. A rebuild makes stale everything a
 * fresh load reads. The textures go only when the rebuild names `graphics`, so the map does not
 * flash on a script edit.
 */
async function gameDataChanged(changed: GameDataChanged): Promise<void> {
  const { status, version: seen } = useGameDataStore.getState();
  if (status === "loading") {
    changedMeanwhile.push(changed);
    return;
  }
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
    const registries = await readLoaded();
    if (!alive()) return;
    const fresh = { ...freshData(), ...registries };
    useGameDataStore.setState(summary === null ? fresh : { summary, ...fresh });
    if (changed.registries.includes(GRAPHICS)) clearTextures();
    await refetch(alive);
  } catch (e) {
    if (alive()) useGameDataStore.setState({ error: ipc.errorMessage(e) });
  }
}

/** Reads what the game data answers for the open document again, until `alive` says no. */
export async function refetch(alive: () => boolean): Promise<void> {
  const state = () => useGameDataStore.getState();
  const { version } = state();
  const missed = changedMeanwhile.filter((changed) => changed.version >= version);
  changedMeanwhile = [];
  for (const changed of missed) void gameDataChanged(changed);
  await useDetailsStore.getState().loadResourceIcons();
  if (!alive()) return;
  await state().refreshSpecial();
  if (!alive()) return;
  await state().refreshScenarioOwners();
  if (!alive()) return;
  await state().fetchNames(nameKeys(state()));
  if (!alive()) return;
  await state().resolveNames(countryNames(), alive);
}
