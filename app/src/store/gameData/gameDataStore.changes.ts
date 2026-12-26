/**
 * How loaded game data lands and keeps up with the files behind it: its registries, the watcher's
 * changes, and what the open document is read again for after either.
 */
import { onGameDataChanged } from "../../api/events";
import * as ipc from "../../api/ipc";
import type { GameDataChanged } from "../../generated/GameDataChanged";
import type { GameDataSummary } from "../../generated/GameDataSummary";
import { setMapNameFont } from "../../lib/visual/mapFont";
import { clearTextures } from "../../lib/visual/textures";
import { useDetailsStore } from "../detailsStore";
import { freshData, useGameDataStore, type GameDataState } from "../gameDataStore";
import { countryNames, nameKeys, renewWords } from "./gameDataStore.names";
import {
  readLoaded,
  UNREAD,
  type FirstUse,
  type FirstUseRegistries,
  type LoadedRegistries,
} from "./gameDataStore.registries";
import { latest } from "../reads";

/** The registry a scenario saved into `map/setup_scenarios` rebuilds, which only the galaxy reads. */
const GALAXY_OPTIONS = "galaxy_options";

/** The registry of models, sprites and the textures they name. */
const GRAPHICS = "graphics";

/** What is read once the game data is loaded, each of which can fail by itself. */
export type GameDataPart =
  "watcher" | "resume" | "registries" | "special" | "owners" | "names" | "texts";

/** Why a part couldn't be read, and what of it is still unread. */
export interface Problem {
  message: string;
  keys: ReadonlySet<string>;
}

/** Says why `keys` of `part` couldn't be read, until `noteRead` hears that each has been. */
export function noteUnread(
  part: GameDataPart,
  message: string,
  keys: Iterable<string> = [part],
): void {
  const { problems } = useGameDataStore.getState();
  const unread = new Set([...(problems.get(part)?.keys ?? []), ...keys]);
  useGameDataStore.setState({ problems: new Map(problems).set(part, { message, keys: unread }) });
}

/** Takes back what was said of `keys` of `part`, or of all of it. */
export function noteRead(part: GameDataPart, keys?: Iterable<string>): void {
  const { problems } = useGameDataStore.getState();
  const problem = problems.get(part);
  if (problem === undefined) return;
  const read = new Set(keys ?? problem.keys);
  const unread = new Set([...problem.keys].filter((key) => !read.has(key)));
  const next = new Map(problems);
  if (unread.size === 0) next.delete(part);
  else next.set(part, { ...problem, keys: unread });
  useGameDataStore.setState({ problems: next });
}

/** The one subscription to the watcher's events, held while game data is loaded. */
let changes: Promise<() => void> | null = null;

/** The game's map font for empire names, or the fallback when the install gives none. */
async function refreshMapFont(): Promise<void> {
  const font = await ipc.getMapFont().catch(() => null);
  await setMapNameFont(font);
}

function watchChanges(): void {
  if (changes !== null) return;
  const asked = onGameDataChanged((changed) => void gameDataChanged(changed));
  changes = asked.catch((e: unknown) => {
    changes = null;
    noteUnread("watcher", ipc.errorMessage(e));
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

/** Takes `lists` as unread, with what each held kept for the pages that show it. */
function unread(
  lists: Partial<FirstUseRegistries>,
): Partial<FirstUseRegistries> & Pick<GameDataState, "heldLists"> {
  const state = useGameDataStore.getState();
  const names = Object.keys(lists) as FirstUse[];
  const here = names.filter((name) => state[name].kind === "ready");
  const held = Object.fromEntries(here.map((name) => [name, state[name]]));
  return { ...lists, heldLists: { ...state.heldLists, ...held } };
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

/** What is still to be read again. A refetch that abandons another does what the other had left. */
const owed = { registries: false, textures: false, document: false };

/** Abandons whatever still reads the game data before this load or unload, and answers the load's token. */
export function startLoad(): number {
  changedMeanwhile = [];
  owed.registries = owed.textures = owed.document = false;
  return tail.next();
}

/**
 * Takes the game data `summary` tells of, once its registries are read, so it is never ready with
 * them empty; false when a later load or an unload has taken the tail from `mine` by then. The
 * core holds the new game data already, so no list read from the old one is given out.
 */
export async function adopt(summary: GameDataSummary, mine: number): Promise<boolean> {
  useGameDataStore.setState(unread(UNREAD));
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
  owed.document = true;
  clearTextures();
  void refreshMapFont();
  return true;
}

/** The lists `registries` make stale: every one, but for a scenario saved into the install. */
function staleLists(registries: readonly string[]): Partial<FirstUseRegistries> {
  const { galaxyShapes } = UNREAD;
  return registries.length > 0 && registries.every((r) => r === GALAXY_OPTIONS)
    ? { galaxyShapes }
    : UNREAD;
}

/**
 * A rebuilt registry, or the watcher pausing or resuming. A rebuild makes stale everything a
 * fresh load reads. The textures go only when a rebuild names `graphics`, so the map does not
 * flash on a script edit.
 */
async function gameDataChanged(changed: GameDataChanged): Promise<void> {
  const { status, version: seen } = useGameDataStore.getState();
  if (status === "loading") {
    changedMeanwhile.push(changed);
    return;
  }
  const { registries, version, watch } = changed;
  useGameDataStore.setState({
    ...(version > seen ? unread(staleLists(registries)) : {}),
    version: Math.max(seen, version),
    watching: watch.watching,
    autoReloadPaused: watch.paused,
    watchReason: watch.reason,
    hotFile: changed.hot_file,
    hotCount: changed.hot_count,
  });
  if (registries.length === 0 || version <= seen) return;
  if (registries.some((r) => r !== GALAXY_OPTIONS)) owed.registries = owed.document = true;
  if (registries.includes(GRAPHICS)) owed.textures = true;
  const alive = claimTail();
  if (!alive()) return;
  try {
    const summary = await ipc.gameDataSummary();
    if (!alive()) return;
    if (owed.registries) {
      const loaded = await readLoaded();
      if (!alive()) return;
      useGameDataStore.setState({ ...freshData(), ...loaded });
      noteRead("names");
      noteRead("texts");
      owed.registries = false;
    }
    if (summary !== null) useGameDataStore.setState({ summary });
    noteRead("registries");
    if (owed.textures) clearTextures();
    owed.textures = false;
    if (owed.document) await refetch(alive);
  } catch (e) {
    if (alive()) noteUnread("registries", ipc.errorMessage(e));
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
  if (!alive()) return;
  renewWords();
  owed.document = false;
}
