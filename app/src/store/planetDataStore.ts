import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { AnomalyChoice } from "../generated/AnomalyChoice";
import type { ColonyTypeView } from "../generated/ColonyTypeView";
import type { DepositTypeView } from "../generated/DepositTypeView";
import type { DigSiteChoice } from "../generated/DigSiteChoice";
import type { ModifierView } from "../generated/ModifierView";
import { useGameDataStore } from "./gameDataStore";
import { keyedReads } from "./reads";

/** The game data keys one planet page shows, each read once per loaded game data. */
export interface PlanetDataKeys {
  deposits: readonly string[];
  modifiers: readonly string[];
  colonyTypes: readonly string[];
  /** Anomaly categories, described by the game's anomaly list. */
  anomalies: readonly string[];
  /** Dig site types, whose stages and description the game's site list gives. */
  digSites: readonly string[];
}

export interface PlanetDataState {
  depositTypes: Map<string, DepositTypeView>;
  modifiers: Map<string, ModifierView>;
  colonyTypes: Map<string, ColonyTypeView>;
  anomalies: Map<string, AnomalyChoice>;
  digSites: Map<string, DigSiteChoice>;
  /** Bumped by `clear`, so a page asks again for what the new game data defines. */
  generation: number;
  /** Reads the keys not yet asked for; a no-op without game data. */
  request(keys: PlanetDataKeys): void;
  clear(): void;
}

/** The reads of one kind of what a page shows, each key once per loaded game data, defined there or not. */
function kindReads<T>(
  kind: keyof PlanetDataKeys,
  fetch: (keys: string[]) => Promise<T[]>,
  land: (views: T[]) => void,
) {
  const answered = new Set<string>();
  const reads = keyedReads(fetch, {
    answered(keys, views) {
      for (const key of keys) answered.add(key);
      land(views);
    },
    // Asked again as the page is next drawn.
    failed: (_, message) => console.warn("planet page", kind, message),
  });
  return {
    request: (keys: readonly string[]) => void reads.read(keys.filter((key) => !answered.has(key))),
    clear() {
      answered.clear();
      reads.clear();
    },
  };
}

/** The reads of a list read whole on the first key a page shows, since the game data offers no read by key. */
function listReads<T>(
  kind: keyof PlanetDataKeys,
  fetch: () => Promise<T[]>,
  land: (views: T[]) => void,
) {
  const { request, clear } = kindReads(kind, fetch, land);
  return { request: (keys: readonly string[]) => request(keys.length > 0 ? [kind] : []), clear };
}

/** Views by their key, laid over what was already read. */
function merged<T extends { key: string }>(
  known: Map<string, T>,
  views: readonly T[],
): Map<string, T> {
  const next = new Map(known);
  for (const view of views) next.set(view.key, view);
  return next;
}

const NOTHING_READ = {
  depositTypes: new Map<string, DepositTypeView>(),
  modifiers: new Map<string, ModifierView>(),
  colonyTypes: new Map<string, ColonyTypeView>(),
  anomalies: new Map<string, AnomalyChoice>(),
  digSites: new Map<string, DigSiteChoice>(),
};

export const usePlanetDataStore = create<PlanetDataState>((set, get) => {
  const reads = {
    deposits: kindReads("deposits", ipc.getDepositTypes, (views) =>
      set({ depositTypes: merged(get().depositTypes, views) }),
    ),
    modifiers: kindReads("modifiers", ipc.getModifiers, (views) =>
      set({ modifiers: merged(get().modifiers, views) }),
    ),
    colonyTypes: kindReads("colonyTypes", ipc.getColonyTypes, (views) =>
      set({ colonyTypes: merged(get().colonyTypes, views) }),
    ),
    anomalies: listReads(
      "anomalies",
      () => ipc.getAnomalyChoices(null, null, false),
      (views) => set({ anomalies: merged(new Map(), views) }),
    ),
    digSites: listReads("digSites", ipc.getDigSiteChoices, (views) =>
      set({ digSites: merged(new Map(), views) }),
    ),
  } satisfies Record<keyof PlanetDataKeys, unknown>;
  const kinds = Object.keys(reads) as (keyof PlanetDataKeys)[];
  return {
    ...NOTHING_READ,
    generation: 0,

    request(keys) {
      if (useGameDataStore.getState().status !== "ready") return;
      for (const kind of kinds) reads[kind].request(keys[kind]);
    },

    clear() {
      for (const kind of kinds) reads[kind].clear();
      set({ ...NOTHING_READ, generation: get().generation + 1 });
    },
  };
});
