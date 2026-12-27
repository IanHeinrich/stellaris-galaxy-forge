/** The systems a window of new systems shows of its highlighted row, rolled once the row has rested. */
import * as ipc from "../../api/ipc";
import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { Placing } from "../../generated/Placing";
import { detailNameKeys } from "../../lib/details/labels";
import type { Pt } from "../../lib/geometry/pt";
import type { Read } from "../../lib/read";
import { clusterRefusal, specialEntries, type SpecialEntry } from "../../lib/specialPicks";
import { loadedNow, useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { heldRead, type HeldRead } from "./heldRead";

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

/** What a window keeps of its highlighted row's systems. */
export interface ShownState {
  /** The highlighted cluster rolled at the point from the seed; null until it is, and for one system. */
  roll: ClusterRoll | null;
  /** The systems last rolled, which stay until the next ones are here. */
  shown: ShownSystems | null;
  /** Why the highlighted row can't be shown, as rolled from the seed. */
  failed: string | null;
}

/** What to roll: the highlighted row, where it goes and what it is rolled from. */
export interface RollAsk {
  key: string;
  placing: Placing;
  point: Pt;
  seed: number;
  extras: boolean;
}

/** The systems shown, where they are the ones asked for now and not the last ones asked for. */
export function shownNow(state: {
  shown: ShownSystems | null;
  highlighted: string | null;
  seed: number;
  extras: boolean;
}): ShownSystems | null {
  const { shown, highlighted, seed, extras } = state;
  return shown?.key === highlighted &&
    shown.seed === seed &&
    shown.extras === extras &&
    shown.gameData === loadedNow()
    ? shown
    : null;
}

export interface ShownRolls {
  /** Drops the roll on its way or still to be asked for. */
  drop(): void;
  /** Rolls what `ask` gives once it has rested, dropping what was said of the row before. */
  rest(): void;
  /** Rolls what `ask` gives now, dropping an answer a newer roll overtook. */
  roll(): Promise<void>;
  /** Waits for the systems asked for now, asking for them at once where they still rest. */
  land(): Promise<void>;
}

/** The rolls of one window: `ask` says what is highlighted now, and `set` keeps what comes back. */
export function shownRolls(
  ask: () => RollAsk | null,
  set: (state: Partial<ShownState>) => void,
): ShownRolls {
  const rolls = latest();
  let resting: ReturnType<typeof setTimeout> | undefined;
  /** The roll last asked for, until it has landed. */
  let rolling: { token: number; landed: Promise<void> } | null = null;

  function drop() {
    clearTimeout(resting);
    rolls.next();
  }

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
    const asked = ask();
    if (asked === null) return;
    const { key, placing, point, seed, extras } = asked;
    const { x, y } = point;
    const gameData = loadedNow();
    let cluster: ClusterRoll | null = null;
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
      const systems = await ipc.showNewSystems(seed, x, y, placing, extras);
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

  return {
    drop,
    roll,
    rest() {
      drop();
      set({ roll: null, failed: null });
      if (ask() !== null) resting = setTimeout(() => void roll(), REST_MS);
    },
    async land() {
      if (rolling === null || !rolls.is(rolling.token)) void roll();
      while (rolling !== null && rolls.is(rolling.token)) await rolling.landed;
    },
  };
}

/** Reads the special systems the open document offers, asked for by the loaded game data. */
export function specialRead(land: (read: Read<SpecialEntry[]>) => void): HeldRead<string> {
  return heldRead<string, SpecialEntry[]>(
    async () => {
      const [layouts, clusters] = await Promise.all([
        ipc.getSpecialLayouts(),
        ipc.getSpecialClusters(),
      ]);
      return specialEntries(layouts, clusters);
    },
    String,
    land,
  );
}
