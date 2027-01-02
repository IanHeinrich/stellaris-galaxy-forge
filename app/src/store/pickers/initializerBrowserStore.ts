import { useMemo } from "react";
import { create } from "zustand";
import type { InitializerView } from "../../generated/InitializerView";
import type { Op } from "../../generated/Op";
import { SPECIAL_GROUP } from "../../lib/addSystemRows";
import type { Pt } from "../../lib/geometry/pt";
import {
  browserEntries,
  browserGroups,
  browserPlacing,
  currentKeys,
  RANDOM_KEY,
  type BrowserEntry,
  type BrowserGroup,
} from "../../lib/initializer/initializerBrowser";
import { isEmpireSpawn } from "../../lib/initializer/initializerGroups";
import { buildIndex, search, type SearchEntry } from "../../lib/initializer/initializerSearch";
import { newSeed } from "../../lib/random";
import { valueOf, WAITING, type Read } from "../../lib/read";
import { clusterRefusal, rolledSystems, type SpecialEntry } from "../../lib/specialPicks";
import { initializersOp } from "../../lib/systemsBatch";
import { useTextMemo } from "../app/languageStore";
import { PREF_KEYS } from "../app/prefKeys";
import { isBoolean, isString, prefField } from "../app/prefs";
import { applySymmetric, withTrackedSystems } from "../editor/editorEdits";
import { hasInitializer } from "../editor/symmetricEdits";
import { addSpecialClusterAt, addSystemAt } from "../editor/systemAddEdits";
import { useGalaxyStore } from "../galaxyStore";
import { requestRegistry } from "../gameData/registryReads";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { useMapChromeStore } from "../mapChromeStore";
import { latest } from "../reads";
import { browseSlice, type BrowseState } from "./browseSlice";
import {
  shownNow,
  shownRolls,
  specialRows,
  type ShownState,
  type ShownSystems,
} from "./shownSystems";

export { RANDOM_KEY, SPECIAL_GROUP };

/** The initializer browser, whose `highlighted` is [`RANDOM_KEY`] or a row's `browserKey`. */
export interface InitializerBrowserState extends BrowseState, ShownState {
  open: boolean;
  /** Whether the choice is written to existing systems or spawns a new one at `pending`. */
  mode: "assign" | "create";
  /** The systems the browser assigns to, captured when it was opened. */
  targets: number[];
  /** Where create mode puts the new system, in world coordinates. */
  pending: Pt | null;
  /** The special systems the open document offers, read each time the browser opens. */
  special: Read<SpecialEntry[]>;
  /** Whether a new system is joined to the systems near it by lanes; remembered. */
  join: boolean;
  /** What the example shown is rolled from: a new one on opening and on Shuffle. */
  seed: number;
  /** This machine's initializer for a new system, `null` for random. */
  defaultKey: string | null;
  /** What `assign` writes; back to the highlighted entry's default on every change of it. */
  spawnWeight: number | null;

  /** Opens the browser over `targets`, at the initializer they share, or at none where they differ. */
  openFor(targets: number[]): void;
  /** Opens the browser to spawn a new system at a world point, on `group` or on the one last picked in it. */
  openToCreate(x: number, y: number, group?: string): void;
  close(): void;
  /** Reads the special systems again after a read that failed. */
  readSpecial(): void;
  /** The game data changed: an open browser reads what it lists and shows again. */
  noteGameData(): void;
  highlight(key: string | null): void;
  /** Rolls another example of the highlighted row. */
  shuffle(): void;
  setJoin(join: boolean): void;
  setSpawnWeight(w: number | null): void;
  /** Remembers the initializer a new system spawns from without being asked; `null` for random. */
  setDefault(key: string | null): void;
  /**
   * Writes the highlighted choice to every target, or adds it, as one op; false when nothing was
   * written. A cluster is added as it is shown, once it is. The browser stays open to change its
   * targets again when asked, and closes once a system is added, whose place it has taken.
   */
  assign(keepOpen?: boolean): Promise<boolean>;
}

const NO_INITIALIZERS: InitializerView[] = [];

/** Every row the browser can list, by name, `special` saying what is special. */
export function useBrowserEntries(special: readonly SpecialEntry[]): BrowserEntry[] {
  const list = useGameDataStore((s) => valueOf(s.initializers));
  const clusters = useInitializerBrowserStore((s) => s.mode === "create");
  return useTextMemo(
    () => browserEntries(list ?? NO_INITIALIZERS, special, clusters),
    [list, special, clusters],
  );
}

/** The tree the browser lists. */
export function useBrowserGroups(entries: readonly BrowserEntry[]): BrowserGroup[] {
  const pinned = useInitializerBrowserStore((s) => s.pinned);
  const recent = useInitializerBrowserStore((s) => s.recent);
  const types = useGameDataStore((s) => s.megastructureTypes);
  return useTextMemo(
    () => browserGroups(entries, pinned, recent, types),
    [entries, pinned, recent, types],
  );
}

/**
 * What the list shows: the query's hits, and with a group selected the hits it holds, in the
 * group's own order: pinned as pinned, recent by recency, the rest by name.
 */
export function visibleEntriesOf(
  index: readonly SearchEntry[],
  query: string,
  group: string | null,
  tree: readonly BrowserGroup[],
): BrowserEntry[] {
  const hits = search(index, query);
  const selected = tree.find((g) => g.id === group);
  if (selected === undefined) return hits;
  const found = new Set(hits);
  return selected.entries.filter((entry) => found.has(entry));
}

/** The entries the list draws, narrowed out of the rows and the tree its caller already holds. */
export function useVisibleEntries(
  entries: readonly BrowserEntry[],
  tree: readonly BrowserGroup[],
): BrowserEntry[] {
  const names = useGameDataStore((s) => s.names);
  const query = useInitializerBrowserStore((s) => s.query);
  const group = useInitializerBrowserStore((s) => s.group);
  const index = useMemo(() => buildIndex(entries, names), [entries, names]);
  return useMemo(() => visibleEntriesOf(index, query, group, tree), [index, query, group, tree]);
}

/** The example shown of the highlighted row, or null until it is here. */
export function exampleNow(state: InitializerBrowserState): ShownSystems | null {
  return shownNow({ ...state, extras: true });
}

function initializerNamed(key: string | null): InitializerView | null {
  const list = valueOf(useGameDataStore.getState().initializers) ?? NO_INITIALIZERS;
  return list.find((entry) => entry.name === key) ?? null;
}

/**
 * Only an empire's own starting system carries a weight; everything else, and any key the game
 * data does not have, writes none.
 */
export function spawnWeightFor(key: string | null): number | null {
  const entry = initializerNamed(key);
  return entry !== null && isEmpireSpawn(entry) ? 1 : null;
}

/** Whether a new system is joined to the systems near it, as last chosen in the window. */
export const joinsNew = (): boolean => JOIN.read();

/**
 * One op for the whole assignment, whether it writes to one system or to many. The weight a
 * spawn point carries is its own op: assigning an initializer leaves whatever weight stands.
 */
function assignOp(targets: readonly number[], initializer: string | null): Op {
  return initializersOp(targets.map((id) => [id, initializer] as const));
}

/** The map draws the random initializer under the empty key. */
function mapKey(key: string | null): string | null {
  if (key === null) return null;
  return key === RANDOM_KEY ? "" : key;
}

/**
 * The initializer every target already carries; `null` when the targets differ, and for one the
 * game data read does not have.
 */
function openingKey(targets: readonly number[]): string | null {
  const current = currentKeys(targets, useGalaxyStore.getState().systems);
  if (current.size !== 1) return null;
  const [shared] = current;
  const read = useGameDataStore.getState().initializers.kind === "ready";
  return !read || shared === RANDOM_KEY || initializerNamed(shared) !== null ? shared : null;
}

const DEFAULT_KEY = prefField<string | null>(PREF_KEYS.initializerDefault, null, isString);
const JOIN = prefField(PREF_KEYS.specialJoin, false, isBoolean);
/** "" for All, which is no group. */
const GROUP = prefField(PREF_KEYS.initializerGroup, "", isString);

export const useInitializerBrowserStore = create<InitializerBrowserState>((set, get) => {
  const rolls = shownRolls(
    () => {
      const { open, highlighted: key, seed } = get();
      const point = openedAt();
      if (!open || key === null || point === null) return null;
      return { key, placing: browserPlacing(key), point, seed, extras: true };
    },
    set,
    () => exampleNow(get()),
  );
  const special = specialRows(rolls, (special) => set({ special }));
  const openings = latest();
  /** The opening an answer being written will close, which a second press would write again. */
  let closing: number | null = null;

  /** Where the example stands: the new system's point, or the first target. */
  function openedAt(): Pt | null {
    const { pending, targets } = get();
    return pending ?? useGalaxyStore.getState().systems.get(targets[0]) ?? null;
  }

  function opened(opening: Partial<InitializerBrowserState>) {
    openings.next();
    set({ open: true, query: "", seed: newSeed(), shown: null, join: JOIN.read(), ...opening });
    requestRegistry("initializers");
    special.open();
  }

  /**
   * Adds `cluster` at `point` as it is shown, once it is; false for one that can't stand there.
   * `writes` hears that it is being added.
   */
  async function addCluster(cluster: string, point: Pt, writes: () => void) {
    const shown = await rolls.landed();
    if (shown === null || shown.cluster === null) return false;
    writes();
    const near = get().join ? rolledSystems(shown.cluster) : null;
    return addSpecialClusterAt(shown.seed, point.x, point.y, cluster, true, near);
  }

  /** Writes `key` as chosen; true too where every system has it already, which makes no edit. */
  async function write(key: string, writes: () => void): Promise<boolean> {
    const { mode, targets, pending, spawnWeight, join } = get();
    const initializer = key === RANDOM_KEY ? null : key;
    if (mode === "create") {
      if (pending === null) return false;
      const placing = browserPlacing(key);
      if (placing.kind === "cluster") return addCluster(placing.cluster, pending, writes);
      writes();
      const weight = initializer === null ? null : spawnWeight;
      return addSystemAt(pending.x, pending.y, initializer, weight, join);
    }
    if (targets.length === 0 || browserPlacing(key).kind === "cluster") {
      return false;
    }
    writes();
    let had = false;
    const applied = await withTrackedSystems(targets, (tracked) =>
      applySymmetric(() => {
        const { systems } = useGalaxyStore.getState();
        const held = tracked.flatMap((t) => (t.id === null ? [] : (systems.get(t.id) ?? [])));
        const ids = held.filter((s) => !hasInitializer(s, initializer)).map((s) => s.id);
        had = held.length > 0 && ids.length === 0;
        return ids.length === 0 ? null : assignOp(ids, initializer);
      }),
    );
    return applied || had;
  }

  /** Writes `key`, then closes its window, or shows again what one that is open offers now. */
  async function answer(key: string, keepOpen: boolean) {
    const opening = openings.current();
    const writes = () => {
      if (!keepOpen) closing = opening;
    };
    try {
      if (!(await write(key, writes))) return false;
    } finally {
      if (closing === opening) closing = null;
    }
    if (key !== RANDOM_KEY) get().noteRecent(key);
    if (!keepOpen && openings.is(opening)) get().close();
    else if (get().open) void special.again();
    return true;
  }

  const browse = browseSlice(set, get, {
    pinned: PREF_KEYS.initializerPins,
    recent: PREF_KEYS.initializerRecent,
  });

  return {
    ...browse,
    open: false,
    mode: "assign",
    targets: [],
    pending: null,
    special: WAITING,
    join: JOIN.read(),
    seed: 0,
    roll: null,
    shown: null,
    failed: null,
    defaultKey: DEFAULT_KEY.read(),
    spawnWeight: null,

    setGroup(group) {
      browse.setGroup(group);
      GROUP.save(group ?? "");
    },

    openFor(targets) {
      if (targets.length === 0) return;
      // The one in use is looked for in all of them, whatever group was picked last.
      opened({ mode: "assign", targets: [...targets], pending: null, group: null });
      get().highlight(openingKey(targets));
      rolls.rest();
    },

    openToCreate(x, y, group = GROUP.read()) {
      const picked = group === "" ? null : group;
      opened({ mode: "create", targets: [], pending: { x, y }, group: picked });
      useMapChromeStore.getState().setHighlightInitializer(mapKey(get().highlighted));
      rolls.rest();
    },

    close() {
      if (!get().open) return;
      openings.next();
      special.clear();
      rolls.drop();
      set({ open: false, roll: null, shown: null, failed: null });
      useMapChromeStore.getState().setHighlightInitializer(null);
    },

    readSpecial() {
      void special.again();
    },

    noteGameData() {
      if (get().open && hasGameData(useGameDataStore.getState())) void special.again();
    },

    highlight(highlighted) {
      if (get().highlighted !== highlighted) {
        set({ highlighted, spawnWeight: spawnWeightFor(highlighted) });
        rolls.rest();
      }
      useMapChromeStore.getState().setHighlightInitializer(mapKey(highlighted));
    },

    shuffle() {
      set({ seed: newSeed() });
      rolls.rest();
      void rolls.roll();
    },

    setJoin(join) {
      set({ join });
      JOIN.save(join);
    },

    setSpawnWeight(spawnWeight) {
      set({ spawnWeight });
    },

    setDefault(key) {
      set({ defaultKey: key });
      DEFAULT_KEY.save(key);
    },

    assign(keepOpen = false) {
      const { highlighted, roll, mode } = get();
      const refused = roll !== null && clusterRefusal(roll) !== null;
      if (highlighted === null || refused || closing === openings.current()) {
        return Promise.resolve(false);
      }
      return answer(highlighted, keepOpen && mode === "assign");
    },
  };
});
