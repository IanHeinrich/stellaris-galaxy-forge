import { create } from "zustand";
import { COMMON_GROUP, placingOf, savedKey } from "../../lib/addSystemRows";
import type { Pt } from "../../lib/geometry/pt";
import { newSeed } from "../../lib/random";
import { WAITING, type Read } from "../../lib/read";
import { clusterRefusal, rolledSystems, type SpecialEntry } from "../../lib/specialPicks";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, isString, prefField } from "../app/prefs";
import {
  addRolledSystemAt,
  addSpecialClusterAt,
  addSpecialSystemAt,
} from "../editor/systemAddEdits";
import { addSavedSystemAt } from "../editor/savedSystemAdd";
import { useGeneratorStore } from "../gameData/generatorStore";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { browseSlice, type BrowseState } from "./browseSlice";
import { useSavedSystemsStore } from "./savedSystemsStore";
import {
  shownNow,
  shownRolls,
  specialRows,
  type ShownState,
  type ShownSystems,
} from "./shownSystems";

export { shownNow };

/** The "Add a system" window, whose `highlighted` is a row's `entryKey`. */
export interface AddSystemState extends BrowseState, ShownState {
  /** Where the system goes, or a cluster's home; null while the window is closed. */
  point: Pt | null;
  /** The special systems the open document offers, read each time the window opens, as My systems are. */
  special: Read<SpecialEntry[]>;
  /** Whether a special system comes with its anomalies, dig sites and megastructures; remembered. */
  extras: boolean;
  /** Whether what is added is joined to the systems near it by lanes; remembered. */
  join: boolean;
  /** What the shown system is rolled from, and the placed one: a new one on opening and on Shuffle. */
  seed: number;

  /** Opens the window for the world point `at`, on `group` or on the one last picked in it. */
  openAt(at: Pt, group?: string): void;
  close(): void;
  /** Reads the special systems again after a read that failed. */
  readSpecial(): void;
  /**
   * The game data changed: an open window reads its rows again, the old ones and the row picked
   * staying meanwhile, and closes where there is none left to read.
   */
  noteGameData(): void;
  /** The saved system `id` changed: a window that shows it shows it as it is now. */
  noteSaved(id: string): void;
  setExtras(extras: boolean): void;
  setJoin(join: boolean): void;
  /** Rolls the highlighted row again from a new seed. */
  shuffle(): void;
  /**
   * Adds the highlighted row at the point as it is shown, and closes; false when nothing was added.
   * With its roll still on the way, it is added once that is shown, unless the player asks for
   * another one or closes the window first.
   */
  place(): Promise<boolean>;
}

const EXTRAS = prefField(PREF_KEYS.specialExtras, true, isBoolean);
const JOIN = prefField(PREF_KEYS.specialJoin, false, isBoolean);
/** "" for All, which is no group. */
const GROUP = prefField(PREF_KEYS.addSystemGroup, COMMON_GROUP, isString);

export const useAddSystemStore = create<AddSystemState>((set, get) => {
  const rolls = shownRolls(
    () => {
      const { point, highlighted: key, seed, extras } = get();
      return point && key !== null ? { key, placing: placingOf(key), point, seed, extras } : null;
    },
    set,
    () => shownNow(get()),
  );
  const special = specialRows(rolls, (special) => set({ special }));
  /** The opening of the window whose system is being added. */
  let adding: Pt | null = null;

  /** Adds `shown` at the point, as it was rolled. */
  function add({ x, y }: Pt, { key, seed, extras, cluster }: ShownSystems): Promise<boolean> {
    const { join } = get();
    const placing = placingOf(key);
    switch (placing.kind) {
      case "saved":
        return addSavedSystemAt(placing.id, x, y, join);
      case "cluster": {
        const near = join && cluster !== null ? rolledSystems(cluster) : null;
        return addSpecialClusterAt(seed, x, y, placing.cluster, extras, near);
      }
      case "system":
        return placing.pick.kind === "layout"
          ? addSpecialSystemAt(seed, x, y, placing.pick.layout, extras, join)
          : addRolledSystemAt(seed, x, y, placing.pick, join);
    }
  }

  /** Reads the rows that aren't special systems: the generated systems, and My systems. */
  function readRows() {
    useGeneratorStore.getState().refreshPicks();
    void useSavedSystemsStore.getState().read();
  }

  const browse = browseSlice(set, get, {
    pinned: PREF_KEYS.specialPins,
    recent: PREF_KEYS.specialRecent,
  });

  return {
    ...browse,
    point: null,
    special: WAITING,
    extras: EXTRAS.read(),
    join: JOIN.read(),
    seed: 0,
    roll: null,
    shown: null,
    failed: null,

    setGroup(group) {
      browse.setGroup(group);
      GROUP.save(group ?? "");
    },

    highlight(key) {
      if (key === get().highlighted) return;
      browse.highlight(key);
      rolls.rest();
    },

    openAt({ x, y }, group = GROUP.read()) {
      set({
        point: { x, y },
        seed: newSeed(),
        join: JOIN.read(),
        group: group === "" ? null : group,
        query: "",
        shown: null,
      });
      rolls.rest();
      readRows();
      special.open();
    },

    close() {
      special.clear();
      useSavedSystemsStore.getState().cancelRename();
      rolls.drop();
      set({ point: null, roll: null, shown: null, failed: null });
    },

    readSpecial() {
      void special.again();
    },

    noteGameData() {
      if (get().point === null) return;
      if (!hasGameData(useGameDataStore.getState())) {
        get().close();
        return;
      }
      readRows();
      void special.again();
    },

    noteSaved(id) {
      const { point, highlighted, shuffle } = get();
      // The new seed is what keeps the system shown so far from being placed.
      if (point !== null && highlighted === savedKey(id)) shuffle();
    },

    setExtras(extras) {
      set({ extras });
      EXTRAS.save(extras);
      void rolls.again();
    },

    setJoin(join) {
      set({ join });
      JOIN.save(join);
    },

    shuffle() {
      set({ seed: newSeed() });
      rolls.rest();
      void rolls.roll();
    },

    async place() {
      const { point, highlighted, roll, failed } = get();
      if (point === null || highlighted === null || adding === point) return false;
      if (failed !== null || (roll !== null && clusterRefusal(roll) !== null)) return false;
      const shown = await rolls.landed();
      if (shown === null) return false;
      adding = point;
      try {
        if (!(await add(point, shown))) return false;
      } finally {
        if (adding === point) adding = null;
      }
      get().noteRecent(shown.key);
      if (get().point === point) get().close();
      return true;
    },
  };
});
