import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import { COMMON_GROUP, placingOf } from "../../lib/addSystemRows";
import { detailNameKeys } from "../../lib/details/labels";
import type { Pt } from "../../lib/geometry/pt";
import { newSeed } from "../../lib/random";
import { WAITING, type Read } from "../../lib/read";
import {
  clusterRefusal,
  rolledSystems,
  specialEntries,
  type ClusterRollState,
  type SpecialEntry,
} from "../../lib/specialPicks";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, isString, prefField } from "../app/prefs";
import {
  addRolledSystemAt,
  addSpecialClusterAt,
  addSpecialSystemAt,
} from "../editor/systemAddEdits";
import { canEdit } from "../fileSessionStore";
import { useGeneratorStore } from "../gameData/generatorStore";
import { hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { browseSlice, type BrowseState } from "./browseSlice";
import { heldRead } from "./heldRead";

/** How long a choice rests before its system is rolled, so a held arrow rolls none on its way. */
export const REST_MS = 100;

/** The systems a row would add, as they would stand once added. */
export interface ShownSystems {
  /** The row they are of. */
  key: string;
  systems: PlacedSystem[];
}

/** The "Add a system" window, whose `highlighted` is a row's `entryKey`. */
export interface AddSystemState extends BrowseState {
  /** Where the system goes, or a cluster's home; null while the window is closed. */
  point: Pt | null;
  /** The special systems the open document offers, read each time the window opens. */
  special: Read<SpecialEntry[]>;
  /** Whether a special system comes with its anomalies, dig sites and megastructures; remembered. */
  extras: boolean;
  /** Whether what is added is joined to the systems near it by lanes; remembered. */
  join: boolean;
  /** What the shown system is rolled from, and the placed one: a new one on opening and on Shuffle. */
  seed: number;
  /** The highlighted cluster rolled at the point from `seed`; null while no cluster is highlighted. */
  roll: ClusterRollState | null;
  /** The systems last rolled, which stay until the next ones are here. */
  shown: ShownSystems | null;
  /** Why the highlighted row can't be added, as rolled from `seed`. */
  failed: string | null;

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
  setExtras(extras: boolean): void;
  setJoin(join: boolean): void;
  /** Rolls the highlighted row again from a new seed. */
  shuffle(): void;
  /** Adds the highlighted row at the point, as rolled from `seed`, and closes; false when nothing was added. */
  place(): Promise<boolean>;
}

const EXTRAS = prefField(PREF_KEYS.specialExtras, true, isBoolean);
const JOIN = prefField(PREF_KEYS.specialJoin, false, isBoolean);
/** "" for All, which is no group. */
const GROUP = prefField(PREF_KEYS.addSystemGroup, COMMON_GROUP, isString);

export const useAddSystemStore = create<AddSystemState>((set, get) => {
  const special = heldRead<string, SpecialEntry[]>(
    async () => {
      const [layouts, clusters] = await Promise.all([
        ipc.getSpecialLayouts(),
        ipc.getSpecialClusters(),
      ]);
      return specialEntries(layouts, clusters);
    },
    String,
    (special) => set({ special }),
  );
  const rolls = latest();
  let resting: ReturnType<typeof setTimeout> | undefined;

  /** Drops the roll on its way or still to be asked for. */
  function drop() {
    clearTimeout(resting);
    rolls.next();
  }

  /** Takes `key` as the row to roll, once it has rested. */
  function rest(key: string | null) {
    drop();
    const cluster = key !== null && placingOf(key).kind === "cluster";
    set({ roll: cluster ? { kind: "rolling" } : null, failed: null });
    if (key !== null) resting = setTimeout(() => void roll(), REST_MS);
  }

  /** Rolls the highlighted row at the point, dropping an answer a newer roll overtook. */
  async function roll() {
    drop();
    const token = rolls.current();
    const { point, seed, highlighted: key, extras } = get();
    if (point === null || key === null) return;
    const { x, y } = point;
    const placing = placingOf(key);
    try {
      if (placing.kind === "cluster") {
        const roll = await ipc.rollSpecialCluster(seed, x, y, placing.cluster);
        if (!rolls.is(token)) return;
        const rolled: ClusterRollState = { kind: "rolled", roll };
        set({ roll: rolled });
        if (clusterRefusal(rolled) !== null) {
          set({ shown: null });
          return;
        }
      }
      const systems = await ipc.showNewSystems(seed, x, y, placing, extras);
      if (!rolls.is(token)) return;
      set({ shown: { key, systems }, failed: null });
      const names = systems.flatMap(({ node, details }) => [
        ...(node.name.literal ? [] : [node.name.key]),
        ...detailNameKeys(details),
      ]);
      void useGameDataStore.getState().fetchNames(names);
    } catch (e) {
      if (!rolls.is(token)) return;
      const reason = ipc.errorMessage(e);
      const unrolled = get().roll?.kind === "rolling";
      set({
        shown: null,
        failed: reason,
        ...(unrolled && { roll: { kind: "failed" as const, reason } }),
      });
    }
  }

  async function readSpecial() {
    await special.read(loadedNow(), true);
    if (get().point !== null) await roll();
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
      rest(key);
    },

    openAt({ x, y }, group = GROUP.read()) {
      special.clear();
      set({
        point: { x, y },
        seed: newSeed(),
        group: group === "" ? null : group,
        query: "",
        shown: null,
      });
      rest(get().highlighted);
      if (canEdit("added_systems")) useGeneratorStore.getState().refreshPicks();
      void special.read(loadedNow(), true);
    },

    close() {
      special.clear();
      drop();
      set({ point: null, roll: null, shown: null, failed: null });
    },

    readSpecial() {
      void readSpecial();
    },

    noteGameData() {
      if (get().point === null) return;
      if (!hasGameData(useGameDataStore.getState())) {
        get().close();
        return;
      }
      if (canEdit("added_systems")) useGeneratorStore.getState().refreshPicks();
      void readSpecial();
    },

    setExtras(extras) {
      set({ extras });
      EXTRAS.save(extras);
      void roll();
    },

    setJoin(join) {
      set({ join });
      JOIN.save(join);
    },

    shuffle() {
      const { highlighted } = get();
      set({ seed: newSeed() });
      rest(highlighted);
      void roll();
    },

    async place() {
      const { point, highlighted: key, extras, join, seed, roll } = get();
      if (point === null || key === null) return false;
      const { x, y } = point;
      const placing = placingOf(key);
      let added: boolean;
      if (placing.kind === "cluster") {
        if (roll?.kind !== "rolled" || clusterRefusal(roll) !== null) return false;
        const near = join ? rolledSystems(roll.roll) : null;
        added = await addSpecialClusterAt(seed, x, y, placing.cluster, extras, near);
      } else if (placing.pick.kind === "layout") {
        added = await addSpecialSystemAt(seed, x, y, placing.pick.layout, extras, join);
      } else {
        added = await addRolledSystemAt(seed, x, y, placing.pick, join);
      }
      if (!added) return false;
      get().noteRecent(key);
      get().close();
      return true;
    },
  };
});
