import { useMemo } from "react";
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { PickedGroup } from "../../lib/browsePicks";
import type { Pt } from "../../lib/geometry/pt";
import { newSeed } from "../../lib/random";
import { valueOf, WAITING, type Read } from "../../lib/read";
import {
  clusterRefusal,
  rolledSystems,
  specialEntries,
  specialKey,
  specialTree,
  visibleSpecials,
  type ClusterRollState,
  type SpecialEntry,
} from "../../lib/specialPicks";
import { browseSlice, type BrowseState } from "./browseSlice";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, prefField } from "../app/prefs";
import { heldRead } from "./heldRead";
import { placePoint, type PlacePoint } from "./placePoint";
import { latest } from "../reads";
import { useTextMemo } from "../app/languageStore";
import { hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { addSpecialClusterAt, addSpecialSystemAt } from "../editor/systemAddEdits";

/** The Special picker, whose `highlighted` is a row's `specialKey`. */
export interface SpecialPickerState extends BrowseState {
  /** Where the picked layout goes, or a cluster's home; null while the picker is closed. */
  point: PlacePoint | null;
  /** The rows the open document offers, read each time the picker opens. */
  entries: Read<SpecialEntry[]>;
  /** Whether the layout comes with its anomalies, dig sites and megastructures; remembered. */
  extras: boolean;
  /** Whether what is added is joined to the systems near it by lanes; remembered. */
  join: boolean;
  /** What a cluster's places are rolled from: a new one each time the picker opens, and on Shuffle. */
  seed: number;
  /** The highlighted cluster rolled at the point from `seed`; null while no cluster is highlighted. */
  roll: ClusterRollState | null;

  /**
   * Opens the picker for the world point `at`, right-clicked at `anchor` in the map area, where the
   * map shows `perUnit` pixels to a world unit; without it the dialog clears only the point.
   */
  openAt(at: Pt, anchor: Pt, perUnit?: Pt): void;
  close(): void;
  /** Reads the rows again after a read that failed. */
  readEntries(): void;
  /**
   * The game data changed: an open picker reads its rows again, the old ones and the row picked
   * staying meanwhile, and closes where there is none left to read.
   */
  noteGameData(): void;
  setExtras(extras: boolean): void;
  setJoin(join: boolean): void;
  /** Rolls the highlighted cluster's places again from a new seed. */
  shuffle(): void;
  /**
   * Adds the highlighted layout at the point, or the highlighted cluster as rolled, and closes;
   * false when nothing was added.
   */
  place(): Promise<boolean>;
}

const EXTRAS = prefField(PREF_KEYS.specialExtras, true, isBoolean);
const JOIN = prefField(PREF_KEYS.specialJoin, false, isBoolean);
const NO_ENTRIES: SpecialEntry[] = [];

/** The row `key` names among `entries`, or null. */
function entryOf(entries: readonly SpecialEntry[] | null, key: string | null): SpecialEntry | null {
  if (key === null) return null;
  return entries?.find((e) => specialKey(e) === key) ?? null;
}

export const useSpecialPickerStore = create<SpecialPickerState>((set, get) => {
  const entries = heldRead<string, SpecialEntry[]>(
    async () => {
      const [layouts, clusters] = await Promise.all([
        ipc.getSpecialLayouts(),
        ipc.getSpecialClusters(),
      ]);
      return specialEntries(layouts, clusters);
    },
    String,
    (entries) => set({ entries }),
  );
  const rolls = latest();
  const entryNow = (key: string | null) => entryOf(valueOf(get().entries), key);

  /** The highlighted row, while the list shows it under the search and the group. */
  function shownNow(): SpecialEntry | null {
    const { entries, pinned, recent, group, query, highlighted } = get();
    const tree = specialTree(valueOf(entries) ?? NO_ENTRIES, pinned, recent);
    return entryOf(visibleSpecials(tree, group, query), highlighted);
  }

  /** Reads the rows the open document offers, then rolls a cluster left highlighted. */
  async function readEntries() {
    await entries.read(loadedNow(), true);
    void rollCluster();
  }

  /** Rolls the highlighted cluster at the point, dropping an answer a newer roll overtook. */
  async function rollCluster() {
    const token = rolls.next();
    const { point, seed, highlighted } = get();
    const entry = entryNow(highlighted);
    if (point === null || entry?.kind !== "cluster") {
      if (get().roll !== null) set({ roll: null });
      return;
    }
    set({ roll: { kind: "rolling" } });
    try {
      const roll = await ipc.rollSpecialCluster(
        seed,
        point.at.x,
        point.at.y,
        entry.pick.cluster.key,
      );
      if (rolls.is(token)) set({ roll: { kind: "rolled", roll } });
    } catch (e) {
      if (rolls.is(token)) set({ roll: { kind: "failed", reason: ipc.errorMessage(e) } });
    }
  }

  const browse = browseSlice(set, get, {
    pinned: PREF_KEYS.specialPins,
    recent: PREF_KEYS.specialRecent,
  });

  return {
    ...browse,
    point: null,
    entries: WAITING,
    extras: EXTRAS.read(),
    join: JOIN.read(),
    seed: 0,
    roll: null,

    highlight(key) {
      if (key === get().highlighted) return;
      browse.highlight(key);
      void rollCluster();
    },

    openAt(at, anchor, perUnit) {
      rolls.next();
      entries.clear();
      set({
        point: placePoint(at, anchor, perUnit),
        seed: newSeed(),
        roll: null,
      });
      void readEntries();
    },

    close() {
      entries.clear();
      rolls.next();
      set({ point: null, roll: null });
    },

    readEntries() {
      void readEntries();
    },

    noteGameData() {
      if (get().point === null) return;
      if (hasGameData(useGameDataStore.getState())) void readEntries();
      else get().close();
    },

    setExtras(extras) {
      set({ extras });
      EXTRAS.save(extras);
    },

    setJoin(join) {
      set({ join });
      JOIN.save(join);
    },

    shuffle() {
      set({ seed: newSeed() });
      void rollCluster();
    },

    async place() {
      const { point, highlighted, extras, join, seed, roll } = get();
      const entry = shownNow();
      if (point === null || highlighted === null || entry === null) return false;
      const { at } = point;
      let added: boolean;
      switch (entry.kind) {
        case "layout":
          added = await addSpecialSystemAt(at.x, at.y, entry.pick.layout.key, extras, join);
          break;
        case "cluster":
          if (roll?.kind !== "rolled" || clusterRefusal(roll) !== null) return false;
          added = await addSpecialClusterAt(
            seed,
            at.x,
            at.y,
            entry.pick.cluster.key,
            extras,
            join ? rolledSystems(roll.roll) : null,
          );
          break;
      }
      if (!added) return false;
      get().noteRecent(highlighted);
      get().close();
      return true;
    },
  };
});

/** The rows the open document offers, once read. */
function useSpecialEntries(): SpecialEntry[] {
  return useSpecialPickerStore((s) => valueOf(s.entries) ?? NO_ENTRIES);
}

/** The groups the picker's tree lists. */
export function useSpecialTree(): PickedGroup<SpecialEntry>[] {
  const entries = useSpecialEntries();
  const pinned = useSpecialPickerStore((s) => s.pinned);
  const recent = useSpecialPickerStore((s) => s.recent);
  return useTextMemo(() => specialTree(entries, pinned, recent), [entries, pinned, recent]);
}

/** The rows the list draws, narrowed out of the tree its caller already holds. */
export function useVisibleSpecials(tree: readonly PickedGroup<SpecialEntry>[]): SpecialEntry[] {
  const group = useSpecialPickerStore((s) => s.group);
  const query = useSpecialPickerStore((s) => s.query);
  return useMemo(() => visibleSpecials(tree, group, query), [tree, group, query]);
}

/** The detail pane's row among those the list shows, or null while none of them is highlighted. */
export function useHighlightedSpecial(visible: readonly SpecialEntry[]): SpecialEntry | null {
  const highlighted = useSpecialPickerStore((s) => s.highlighted);
  return useMemo(() => entryOf(visible, highlighted), [visible, highlighted]);
}
