import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { NameTemplate } from "../generated/NameTemplate";
import { templateKey } from "../lib/names";
import { NAMES_BATCH } from "./batching";
import { loadedNow, useGameDataStore, type GameDataState } from "./gameDataStore";
import { noteRead, noteUnread } from "./gameDataStore.changes";
import { useGalaxyStore } from "./galaxyStore";
import { keyedReads } from "./reads";

/** The templates a render asked for, resolved together on the next tick. */
let queued: NameTemplate[] = [];
let flushing: ReturnType<typeof setTimeout> | null = null;
/** Every name already asked for, so a miss is asked for once however often it is shown. */
const requested = new Set<string>();

/** The keys the game data loaded as `of` has no name for, kept apart so a reader's fallback holds. */
let unnamed = { of: "", keys: new Set<string>() };

function unnamedNow(): Set<string> {
  const of = loadedNow();
  if (unnamed.of !== of) unnamed = { of, keys: new Set() };
  return unnamed.keys;
}

const nameReads = keyedReads((keys: string[]) => ipc.getNames(keys), {
  scope: loadedNow,
  batch: NAMES_BATCH,
  answered(keys, resolved) {
    const missing = unnamedNow();
    const found = keys.filter((key) => key in resolved);
    for (const key of keys) if (!(key in resolved)) missing.add(key);
    noteRead("names", keys);
    if (found.length === 0) return;
    const names = new Map(useGameDataStore.getState().names);
    for (const key of found) names.set(key, resolved[key]);
    useGameDataStore.setState({ names });
  },
  failed: (keys, message) => noteUnread("names", message, keys),
});

/** Drops what was resolved from the game data that is going away, and what was asked for. */
export function forgetNames(): Map<string, string> {
  nameReads.clear();
  unnamed.keys.clear();
  requested.clear();
  queued = [];
  return new Map();
}

type NameActions = Pick<
  GameDataState,
  "fetchNames" | "resolveNames" | "requestName" | "displayNameOf"
>;

/** Name resolution: localisation keys and name templates, each asked for once per game data. */
export function nameActions(
  set: StoreApi<GameDataState>["setState"],
  get: StoreApi<GameDataState>["getState"],
): NameActions {
  /** The guard a batch loop takes when its caller holds none: the game data must not change hands. */
  function sameGameData(): () => boolean {
    const { status, version } = get();
    return () => {
      const now = get();
      return now.status === status && now.version === version;
    };
  }

  return {
    async fetchNames(keys) {
      const { status, names } = get();
      if (status !== "ready") return;
      const missing = unnamedNow();
      await nameReads.read(keys.filter((key) => !names.has(key) && !missing.has(key)));
    },

    async resolveNames(names, alive) {
      const wanted = names.filter((name) => {
        const key = templateKey(name);
        if (get().names.has(key) || requested.has(key)) return false;
        requested.add(key);
        return true;
      });
      const still = alive ?? sameGameData();
      for (let i = 0; i < wanted.length; i += NAMES_BATCH) {
        const batch = wanted.slice(i, i + NAMES_BATCH);
        try {
          const resolved = await ipc.resolveNames(batch);
          if (!still()) return;
          const names = new Map(get().names);
          batch.forEach((name, n) => names.set(templateKey(name), resolved[n] ?? ""));
          set({ names });
          noteRead("names", batch.map(templateKey));
        } catch (e) {
          for (const name of batch) requested.delete(templateKey(name));
          if (still()) noteUnread("names", ipc.errorMessage(e), batch.map(templateKey));
          return;
        }
      }
    },

    requestName(name) {
      const key = templateKey(name);
      if (get().names.has(key) || requested.has(key)) return;
      queued.push(name);
      flushing ??= setTimeout(() => {
        flushing = null;
        const batch = queued;
        queued = [];
        void get().resolveNames(batch);
      });
    },

    displayNameOf(key) {
      return get().names.get(key);
    },
  };
}

/**
 * Every localisation key the open galaxy shows: the names of its systems and nebulae, and the ship
 * sizes the game names its starbase levels by.
 */
export function nameKeys({ starbaseLevels }: Pick<GameDataState, "starbaseLevels">): string[] {
  const { galaxy } = useGalaxyStore.getState();
  if (galaxy === null) return [];
  return [
    ...[...galaxy.systems, ...galaxy.nebulae]
      .map((node) => node.name)
      .filter((name) => !name.literal)
      .map((name) => name.key),
    ...[...starbaseLevels.values()].flatMap((level) => level.ship_size ?? []),
  ];
}

/** The name template of every country in the open galaxy. */
export function countryNames(): NameTemplate[] {
  return useGalaxyStore.getState().galaxy?.countries.map((c) => c.name) ?? [];
}
