import type { StoreApi } from "zustand";
import * as ipc from "../../api/ipc";
import type { NameTemplate } from "../../generated/NameTemplate";
import { templateKey } from "../../lib/names";
import { NAMES_BATCH } from "../batching";
import { hasGameData, loadedNow, useGameDataStore, type GameDataState } from "../gameDataStore";
import { noteRead, noteUnread } from "./gameDataStore.changes";
import { useGalaxyStore } from "../galaxyStore";
import { keyedReads } from "../reads";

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

/** Whether the game data has named each of `keys`, or has said that it names no such thing. */
export function namesRead(keys: readonly string[]): boolean {
  const { names } = useGameDataStore.getState();
  const none = unnamedNow();
  return keys.every((key) => names.has(key) || none.has(key));
}

/** The names the game data before this one gave, shown until this one's are here. */
let staleNames = new Set<string>();
/** The templates resolved so far by their `templateKey`, to resolve them again. */
const templates = new Map<string, NameTemplate>();

/** Whether `names` holds `key` as the game data loaded now has it. */
function known(names: GameDataState["names"], key: string): boolean {
  return names.has(key) && !staleNames.has(key);
}

const nameReads = keyedReads((keys: string[]) => ipc.getNames(keys), {
  scope: loadedNow,
  batch: NAMES_BATCH,
  answered(keys, resolved) {
    const missing = unnamedNow();
    const held = useGameDataStore.getState().names;
    for (const key of keys) {
      staleNames.delete(key);
      if (!(key in resolved)) missing.add(key);
    }
    noteRead("names", keys);
    const changed = keys.filter((key) => held.get(key) !== resolved[key]);
    if (changed.length === 0) return;
    const names = new Map(held);
    for (const key of changed) {
      if (key in resolved) names.set(key, resolved[key]);
      else names.delete(key);
    }
    useGameDataStore.setState({ names });
  },
  failed: (keys, message) => noteUnread("names", message, keys),
});

/** The texts the game data before this one gave, shown until this one's are here. */
let staleTexts = new Set<string>();

const textReads = keyedReads((keys: string[]) => ipc.getGameTexts(keys), {
  scope: loadedNow,
  batch: NAMES_BATCH,
  answered(keys, resolved) {
    const texts = new Map(useGameDataStore.getState().texts);
    for (const key of keys) {
      staleTexts.delete(key);
      texts.set(key, resolved[key] ?? "");
    }
    useGameDataStore.setState({ texts });
    noteRead("texts", keys);
  },
  failed: (keys, message) => noteUnread("texts", message, keys),
});

function dropAsks(): void {
  nameReads.clear();
  unnamed.keys.clear();
  requested.clear();
  queued = [];
}

/** Drops what was resolved from the game data that is going away, and what was asked for. */
export function forgetNames(): Map<string, string> {
  dropAsks();
  staleNames.clear();
  templates.clear();
  return new Map();
}

/** Marks every name in `names` as from game data that others replace; `renewWords` asks for theirs. */
export function staleNamesIn(names: Map<string, string>): Map<string, string> {
  dropAsks();
  staleNames = new Set(names.keys());
  return new Map(names);
}

/** Drops the texts read from the game data that is going away, and what was asked for. */
export function forgetTexts(): Map<string, string> {
  textReads.clear();
  staleTexts.clear();
  return new Map();
}

/** `staleNamesIn` for `texts`. */
export function staleTextsIn(texts: Map<string, string>): Map<string, string> {
  textReads.clear();
  staleTexts = new Set(texts.keys());
  return new Map(texts);
}

/** Asks again for every name and text still shown from the game data before this one. */
export function renewWords(): void {
  const { fetchNames, resolveNames, fetchTexts } = useGameDataStore.getState();
  const stale = [...staleNames];
  void fetchNames(stale.filter((key) => !templates.has(key)));
  void resolveNames(stale.flatMap((key) => templates.get(key) ?? []));
  void fetchTexts([...staleTexts]);
}

type NameActions = Pick<
  GameDataState,
  "fetchNames" | "resolveNames" | "requestName" | "displayNameOf" | "fetchTexts"
>;

/** Localisation keys, name templates and game texts, each asked for once per game data. */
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
      if (!hasGameData(get())) return;
      const { names } = get();
      const missing = unnamedNow();
      await nameReads.read(keys.filter((key) => !known(names, key) && !missing.has(key)));
    },

    async resolveNames(names, alive) {
      const wanted = names.filter((name) => {
        const key = templateKey(name);
        if (known(get().names, key) || requested.has(key)) return false;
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
          batch.forEach((name, n) => {
            const key = templateKey(name);
            staleNames.delete(key);
            templates.set(key, name);
            names.set(key, resolved[n] ?? "");
          });
          set({ names });
          noteRead("names", batch.map(templateKey));
        } catch (e) {
          for (const name of batch) requested.delete(templateKey(name));
          if (!still()) return;
          const keys = batch.map(templateKey);
          const before = get().problems.get("names")?.keys;
          noteUnread("names", ipc.errorMessage(e), keys);
          // What shows these names is drawn again without them, which asks for them again. A second
          // failure changes nothing it shows, so it isn't.
          if (keys.some((key) => !before?.has(key))) set({ names: new Map(get().names) });
          return;
        }
      }
    },

    requestName(name) {
      const key = templateKey(name);
      if (known(get().names, key) || requested.has(key)) return;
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

    async fetchTexts(keys) {
      if (!hasGameData(get())) return;
      const { texts } = get();
      await textReads.read(
        keys.filter((key) => key !== "" && (!texts.has(key) || staleTexts.has(key))),
      );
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
