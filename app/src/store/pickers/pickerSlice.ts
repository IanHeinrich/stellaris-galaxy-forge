import type { PickerTarget, PickTarget } from "../../lib/details/picker";
import { WAITING, type Read } from "../../lib/read";
import { useGameDataStore } from "../gameDataStore";
import { heldRead } from "./heldRead";
import { useOpCheckStore } from "../app/opCheckStore";

/**
 * What every picker on a planet's or a system's page keeps. It lives in a store rather than the
 * component because an add makes the page read its target again, which draws the page anew: the
 * picker stays open, with its search, its chip and the line saying what was added.
 */
export interface PickerState<C extends string, T, G extends PickTarget = PickerTarget> {
  /** The target whose picker is open; `null` when none is. */
  target: G | null;
  query: string;
  chip: C;
  /** What the last add added, until the next edit, undo or redo. */
  added: string | null;
  /** What the picker offers its target. While the same one's is read again, the last list stays. */
  choices: Read<T[]>;
  /**
   * An add takes its row out of the list, and the next row takes its place, so a held Enter adds
   * once.
   */
  addTakesRow: boolean;
  setQuery(query: string): void;
  setChip(chip: C): void;
  /**
   * Opens on `target` and reads its list, keeping the search and chip when it is the one already
   * open. Resolves once the list is here or has failed.
   */
  open(target: G): Promise<void>;
  /** Reads the list for the open target as the picker now stands: again, where it failed. */
  readChoices(): Promise<void>;
  /** Says what was added, until another edit, undo or redo. */
  say(added: string): void;
  close(): void;
  /** Closed, with nothing read. */
  reset(): void;
}

/** Where a picker's list comes from. */
export interface ChoicesSource<T, G extends PickTarget = PickerTarget> {
  /** What the list depends on in a target, besides the game data. */
  keyOf(target: G): string;
  read(target: G): Promise<T[]>;
  /** See `PickerState.addTakesRow`; false when left out. */
  addTakesRow?: boolean;
}

/** A closed picker's state, its search and chip cleared. */
export const PICKER_CLOSED = { target: null, query: "", chip: "All", added: null } as const;

/** The closed state and the actions every picker's store shares; each store adds its `add`. */
export function pickerSlice<C extends string, T, G extends PickTarget = PickerTarget>(
  set: (partial: Partial<PickerState<C, T, G>>) => void,
  get: () => PickerState<C, T, G>,
  source: ChoicesSource<T, G>,
): PickerState<C, T, G> {
  const closed = { ...PICKER_CLOSED, chip: "All" as C };
  const list = heldRead(
    (target: G) => source.read(target),
    (target) => `${useGameDataStore.getState().version}|${source.keyOf(target)}`,
    (choices: Read<T[]>) => set({ choices }),
  );
  return {
    ...closed,
    choices: WAITING,
    addTakesRow: source.addTakesRow === true,
    setQuery: (query) => set({ query }),
    setChip: (chip) => set({ chip }),

    open(target) {
      const was = get().target;
      const same = was?.key === target.key;
      if (!same) set({ ...closed, target });
      else if (was !== target) set({ target });
      return list.read(target, same);
    },

    readChoices() {
      const { target } = get();
      return target === null ? Promise.resolve() : list.read(target, true);
    },

    say(added) {
      const { edits } = useOpCheckStore.getState();
      set({ added });
      const stop = useOpCheckStore.subscribe((now) => {
        if (now.edits === edits) return;
        stop();
        if (get().added === added) set({ added: null });
      });
    },

    close() {
      list.drop();
      set({ ...closed });
    },

    reset() {
      list.clear();
      set({ ...closed });
    },
  };
}

/** Whether the picker is still open on `target`, so a late add may still act on it. */
export function stillOn(state: { target: PickTarget | null }, target: PickTarget): boolean {
  return state.target?.key === target.key;
}
