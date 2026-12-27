import type { PickerTarget, PickTarget } from "../../lib/details/picker";
import { t } from "../../lib/i18n/index";
import { ready, WAITING, type Read } from "../../lib/read";
import { listed } from "../../lib/text";
import { hasGameData, useGameDataStore, type GameDataState } from "../gameDataStore";
import { heldRead, type HeldRead } from "./heldRead";
import { useOpCheckStore } from "../app/opCheckStore";

/**
 * What every picker keeps. It lives in a store because the page opens the picker and a window over
 * the map draws it, and because an add makes the page read its target again, which draws the page
 * anew: the picker stays open, with its search, its chip and the line saying what was added.
 */
export interface PickerState<C extends string, T, G extends PickTarget = PickerTarget> {
  /** The target whose picker is open; `null` when none is. */
  target: G | null;
  query: string;
  chip: C;
  /** What the last add added, or each of a run of adds, until another edit, undo or redo. */
  added: string | null;
  /** What the picker offers its target. While the same one's is read again, the last list stays. */
  choices: Read<T[]>;
  setQuery(query: string): void;
  setChip(chip: C): void;
  /**
   * Opens on `target` and reads its list, keeping the search and chip when it is the one already
   * open. Resolves once the list is here or has failed.
   */
  open(target: G): Promise<void>;
  /** Reads the list for the open target as the picker now stands: again, where it failed. */
  readChoices(): Promise<void>;
  /**
   * Says what was added, until another edit, undo or redo. Adds one after another are said as one
   * line of their names, each with how often it was added.
   */
  say(added: string, name: string): void;
  close(): void;
  /**
   * The game data changed, or its registries read again landed: an open picker reads its list again
   * and keeps the rest, and closes where there is no game data left.
   */
  noteGameData(): void;
  /** Closed, with nothing read. */
  reset(): void;
}

/** Where a picker's list comes from. */
export interface ChoicesSource<T, G extends PickTarget = PickerTarget> {
  /** What the list depends on in a target, besides the game data. */
  keyOf(target: G): string;
  read(target: G): Promise<T[]>;
}

/** A registry the game data store has read already, as it holds it. */
type HeldRegistry<T> = ReadonlyMap<string, T> | readonly T[];

/** A picker's list that is all of one registry read with the game data. */
export interface RegistrySource<T> {
  registry(data: GameDataState): HeldRegistry<T>;
}

/** What `registry` holds as a picker's list, which changes when a registry read again lands. */
function registryList<T>(
  registry: RegistrySource<T>["registry"],
  land: (read: Read<T[]>) => void,
): Pick<HeldRead<unknown>, "read" | "drop" | "clear"> {
  let held: HeldRegistry<T> | null = null;
  return {
    read() {
      const now = registry(useGameDataStore.getState());
      if (now !== held) {
        held = now;
        land(ready([...now.values()]));
      }
      return Promise.resolve();
    },
    drop: () => undefined,
    clear() {
      held = null;
      land(WAITING);
    },
  };
}

/** A closed picker's state, its search and chip cleared. */
export const PICKER_CLOSED = { target: null, query: "", chip: "All", added: null } as const;

/** The names of the adds made one after another, and how many edits there had been by the last. */
interface Run {
  names: readonly string[];
  edits: number;
}
const NO_RUN: Run = { names: [], edits: -1 };

/** `names` for the line a run says, each once: "Hot Springs ×2, Rich Mountains". */
function countedNames(names: readonly string[]): string {
  const times = new Map<string, number>();
  for (const name of names) times.set(name, (times.get(name) ?? 0) + 1);
  const each = [...times].map(([name, count]) =>
    count === 1 ? name : t("entity.picker.added_times", { name, count: String(count) }),
  );
  return listed(each, "comma");
}

/** The closed state and the actions every picker's store shares; each store adds its `add`. */
export function pickerSlice<C extends string, T, G extends PickTarget = PickerTarget>(
  set: (partial: Partial<PickerState<C, T, G>>) => void,
  get: () => PickerState<C, T, G>,
  source: ChoicesSource<T, G> | RegistrySource<T>,
): PickerState<C, T, G> {
  const closed = { ...PICKER_CLOSED, chip: "All" as C };
  const land = (choices: Read<T[]>) => set({ choices });
  const list =
    "registry" in source
      ? registryList(source.registry, land)
      : heldRead(
          (target: G) => source.read(target),
          (target) => `${useGameDataStore.getState().version}|${source.keyOf(target)}`,
          land,
        );
  let run = NO_RUN;
  return {
    ...closed,
    choices: WAITING,
    setQuery: (query) => set({ query }),
    setChip: (chip) => set({ chip }),

    open(target) {
      const was = get().target;
      const same = was?.key === target.key;
      if (!same) {
        run = NO_RUN;
        set({ ...closed, target });
      } else if (was !== target) set({ target });
      return list.read(target, same);
    },

    readChoices() {
      const { target } = get();
      return target === null ? Promise.resolve() : list.read(target, true);
    },

    say(line, name) {
      const { edits } = useOpCheckStore.getState();
      const names = edits === run.edits + 1 ? [...run.names, name] : [name];
      run = { names, edits };
      const added =
        names.length === 1
          ? line
          : t("entity.picker.added_run", {
              count: String(names.length),
              names: countedNames(names),
            });
      set({ added });
      const stop = useOpCheckStore.subscribe((now) => {
        if (now.edits === edits) return;
        stop();
        if (get().added === added) set({ added: null });
      });
    },

    close() {
      list.drop();
      run = NO_RUN;
      set({ ...closed });
    },

    noteGameData() {
      if (!hasGameData(useGameDataStore.getState())) get().reset();
      else if (get().target === null) list.clear();
      else void get().readChoices();
    },

    reset() {
      list.clear();
      run = NO_RUN;
      set({ ...closed });
    },
  };
}

/** Whether the picker is still open on `target`, so a late add may still act on it. */
export function stillOn(state: { target: PickTarget | null }, target: PickTarget): boolean {
  return state.target?.key === target.key;
}
