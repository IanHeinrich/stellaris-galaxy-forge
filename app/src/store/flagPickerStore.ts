/**
 * The Add flag picker on a page: the catalogue's groups for the holders' level, and the rows the
 * catalogue sends for the chip and the search. It adds with `AddFlag`, one Batch for several.
 */
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { FlagGroupCount } from "../generated/FlagGroupCount";
import type { FlagHolder } from "../generated/FlagHolder";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { PickTarget } from "../lib/details/picker";
import {
  chipGroup,
  groupsByName,
  ROW_GROUPS,
  type FlagChip,
  type FlagGroupKind,
  type FlagPickRow,
} from "../lib/flagPicker";
import { flagHolders, holdersCounted, type HeldFlags } from "../lib/gameFlags";
import { setFlagOn, type FlagSends } from "./flagStore";
import { useGameDataStore } from "./gameDataStore";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";
import { latest } from "./reads";

/** What the flag picker adds to: one holder, or several of one kind, each that lacks the flag. */
export interface FlagTarget extends PickTarget {
  holders: readonly HeldFlags[];
  level: FlagLevel;
  /** The system whose details a check of an add is staled by; `null` for none. */
  system: number | null;
  /** What an add to several holders is sent through; `null` for one holder. */
  sends: FlagSends | null;
}

/** The holder a check of adding `name` to `target` asks about: the first that lacks it. */
export function probeHolder(target: FlagTarget, name: string): FlagHolder | null {
  const each = target.holders.find((held) => !held.names.includes(name)) ?? target.holders[0];
  return each?.holder ?? null;
}

export interface FlagPickerState extends PickerState<FlagChip, FlagRow, FlagTarget> {
  /** The groups of the level last opened on, `null` until read. */
  groups: { level: FlagLevel; list: readonly FlagGroupCount[] } | null;
  /** The group each flag of the level opened on is named by, `null` until read. */
  grouped: { level: FlagLevel; names: ReadonlyMap<string, FlagGroupKind> } | null;
  /** The rows last read, shown while the next chip or search is read. */
  shown: readonly FlagRow[] | null;
  open(target: FlagTarget): void;
  /** Adds `row` to each open holder that lacks it, and says so. */
  add(row: FlagPickRow): Promise<void>;
}

/** The rows of `level` for `chip` and the search `text`, as the catalogue sends them. */
async function readRows(level: FlagLevel, chip: FlagChip, text: string): Promise<FlagRow[]> {
  const group = chipGroup(chip);
  if (group === null) return ipc.searchFlags(level, text);
  const inGroup = await ipc.getFlagsIn(level, group);
  if (text === "") return inGroup;
  const found = new Set((await ipc.searchFlags(level, text)).map((row) => row.name));
  return inGroup.filter((row) => found.has(row.name));
}

const groupReads = latest();

export const useFlagPickerStore = create<FlagPickerState>((set, get) => {
  const slice = pickerSlice<FlagChip, FlagRow, FlagTarget>(set, get, {
    keyOf: (target) => `${target.level}|${get().chip}|${get().query.trim()}`,
    read: (target) => readRows(target.level, get().chip, get().query.trim()),
    name: "flag choices",
  });
  const reload = () => {
    const target = get().target;
    if (target === null) return;
    void get()
      .load(target)
      .then(
        (list) => {
          if (stillOn(get(), target)) set({ shown: list });
        },
        () => undefined,
      );
  };
  return {
    ...slice,
    groups: null,
    grouped: null,
    shown: null,

    setQuery(query) {
      set({ query });
      reload();
    },

    setChip(chip) {
      set({ chip });
      reload();
    },

    open(target) {
      const was = get().target;
      get().openOn(target);
      if (was?.key !== target.key) set({ shown: null });
      reload();
      const version = useGameDataStore.getState().version;
      const { groups } = get();
      if (groups?.level === target.level && groupsVersion === version) return;
      set({ groups: null, grouped: null });
      const token = groupReads.next();
      groupsVersion = version;
      const { level } = target;
      void ipc.getFlagGroups(level).then(
        async (list) => {
          if (!groupReads.is(token)) return;
          set({ groups: { level, list } });
          const kinds = ROW_GROUPS.filter((kind) => list.some(({ group }) => group.kind === kind));
          const lists = await Promise.all(kinds.map((kind) => ipc.getFlagsIn(level, { kind })));
          const names = new Map(kinds.map((kind, i) => [kind, lists[i].map((row) => row.name)]));
          if (groupReads.is(token)) set({ grouped: { level, names: groupsByName(names) } });
        },
        () => undefined,
      );
    },

    async add(row) {
      const target = get().target;
      if (target === null) return;
      const { holders } = target;
      const lacking = flagHolders(holders, row.name).lack;
      if ((await setFlagOn(holders, row.name, true, target.sends)) && stillOn(get(), target)) {
        const to =
          holders.length === 1 ? "" : ` to ${holdersCounted(lacking[0].kind, lacking.length)}`;
        set({ added: `Added ${row.name}${to}` });
      }
    },

    close() {
      slice.close();
      set({ shown: null });
    },

    reset() {
      slice.reset();
      groupReads.next();
      groupsVersion = null;
      set({ groups: null, grouped: null, shown: null });
    },
  };
});

/** The game data version the held groups were read at. */
let groupsVersion: number | null = null;
