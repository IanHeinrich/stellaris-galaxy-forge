import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import { COMMON_GROUP, placingOf, savedKey } from "../../lib/addSystemRows";
import { detailNameKeys } from "../../lib/details/labels";
import type { Pt } from "../../lib/geometry/pt";
import { newSeed } from "../../lib/random";
import { WAITING, type Read } from "../../lib/read";
import {
  clusterRefusal,
  rolledSystems,
  specialEntries,
  type SpecialEntry,
} from "../../lib/specialPicks";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, isString, prefField } from "../app/prefs";
import {
  addRolledSystemAt,
  addSpecialClusterAt,
  addSpecialSystemAt,
} from "../editor/systemAddEdits";
import { addSavedSystemAt } from "../editor/savedSystemAdd";
import { canEdit } from "../fileSessionStore";
import { useGeneratorStore } from "../gameData/generatorStore";
import { hasGameData, loadedNow, useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { browseSlice, type BrowseState } from "./browseSlice";
import { heldRead } from "./heldRead";
import { useSavedSystemsStore } from "./savedSystemsStore";

/** How long a choice rests before its system is rolled, so a held arrow rolls none on its way. */
export const REST_MS = 100;

/** The systems a row would add, as they would stand once added. */
export interface ShownSystems {
  /** The row they are of, and what else they were rolled from. */
  key: string;
  seed: number;
  extras: boolean;
  gameData: string;
  /** The places and lanes of a cluster's systems; null for one system. */
  cluster: ClusterRoll | null;
  systems: PlacedSystem[];
}

/** The "Add a system" window, whose `highlighted` is a row's `entryKey`. */
export interface AddSystemState extends BrowseState {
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
  /** The highlighted cluster rolled at the point from `seed`; null until it is, and for one system. */
  roll: ClusterRoll | null;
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

/** The systems shown, where they are the ones asked for now and not the last ones asked for. */
export function shownNow(state: AddSystemState): ShownSystems | null {
  const { shown, highlighted, seed, extras } = state;
  return shown?.key === highlighted &&
    shown.seed === seed &&
    shown.extras === extras &&
    shown.gameData === loadedNow()
    ? shown
    : null;
}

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
  /** The roll last asked for, until it has landed. */
  let rolling: { token: number; landed: Promise<void> } | null = null;
  const wanted = latest();
  /** The opening of the window whose system is being added. */
  let adding: Pt | null = null;

  /** Drops the roll on its way or still to be asked for. */
  function drop() {
    clearTimeout(resting);
    rolls.next();
  }

  /** Takes `key` as the row to roll, once it has rested. */
  function rest(key: string | null) {
    drop();
    wanted.next();
    set({ roll: null, failed: null });
    if (key !== null) resting = setTimeout(() => void roll(), REST_MS);
  }

  /** Rolls the highlighted row at the point, dropping an answer a newer roll overtook. */
  function roll(): Promise<void> {
    drop();
    const token = rolls.current();
    const landed = rollAs(token).finally(() => {
      if (rolling?.token === token) rolling = null;
    });
    rolling = { token, landed };
    return landed;
  }

  async function rollAs(token: number) {
    const { point, seed, highlighted: key, extras } = get();
    if (point === null || key === null) return;
    const { x, y } = point;
    const placing = placingOf(key);
    const gameData = loadedNow();
    let cluster: ClusterRoll | null = null;
    const show = () =>
      placing.kind === "saved"
        ? ipc.showSavedSystem(placing.id, x, y)
        : ipc.showNewSystems(seed, x, y, placing, extras);
    try {
      if (placing.kind === "cluster") {
        cluster = await ipc.rollSpecialCluster(seed, x, y, placing.cluster);
        if (!rolls.is(token)) return;
        set({ roll: cluster });
        if (clusterRefusal(cluster) !== null) {
          set({ shown: null });
          return;
        }
      }
      const systems = await show();
      if (!rolls.is(token)) return;
      set({ shown: { key, seed, extras, gameData, cluster, systems }, failed: null });
      const names = systems.flatMap(({ node, details }) => [
        ...(node.name.literal ? [] : [node.name.key]),
        ...detailNameKeys(details),
      ]);
      void useGameDataStore.getState().fetchNames(names);
    } catch (e) {
      if (!rolls.is(token)) return;
      set({ shown: null, failed: ipc.errorMessage(e) });
    }
  }

  /** Waits for the systems asked for now, asking for them at once where they still rest. */
  async function land() {
    if (rolling === null || !rolls.is(rolling.token)) void roll();
    while (rolling !== null && rolls.is(rolling.token)) await rolling.landed;
  }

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

  /** Reads what only a save's new system can be: its generated systems, and My systems. */
  function readForSave() {
    if (!canEdit("added_systems")) return;
    useGeneratorStore.getState().refreshPicks();
    void useSavedSystemsStore.getState().read();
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
      readForSave();
      void special.read(loadedNow(), true);
    },

    close() {
      special.clear();
      useSavedSystemsStore.getState().cancelRename();
      drop();
      wanted.next();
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
      readForSave();
      void readSpecial();
    },

    noteSaved(id) {
      const { point, highlighted, shuffle } = get();
      // The new seed is what keeps the system shown so far from being placed.
      if (point !== null && highlighted === savedKey(id)) shuffle();
    },

    setExtras(extras) {
      wanted.next();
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
      const { point, highlighted, roll, failed } = get();
      if (point === null || highlighted === null || adding === point) return false;
      if (failed !== null || (roll !== null && clusterRefusal(roll) !== null)) return false;
      const want = wanted.next();
      if (shownNow(get()) === null) await land();
      const shown = shownNow(get());
      if (!wanted.is(want) || shown === null) return false;
      adding = point;
      try {
        if (!(await add(point, shown))) return false;
      } finally {
        adding = null;
      }
      get().noteRecent(shown.key);
      if (get().point === point) get().close();
      return true;
    },
  };
});
