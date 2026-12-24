/**
 * The flag picker: the catalogue's groups for a level, and the rows the catalogue sends for the
 * chip and the search. On a page it adds with `AddFlag`, one Batch for several holders; for the
 * Flag brush it only chooses a name.
 */
import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { FlagGroupCount } from "../generated/FlagGroupCount";
import type { FlagHolder } from "../generated/FlagHolder";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { Op } from "../generated/Op";
import type { PickTarget } from "../lib/details/picker";
import { msg, t } from "../lib/i18n";
import {
  chipGroup,
  groupsByName,
  ROW_GROUPS,
  type FlagChip,
  type FlagGroupKind,
  type FlagPickRow,
} from "../lib/flagPicker";
import {
  addFlagOp,
  flagHolders,
  HOLDER_COUNTS,
  removeFlagOp,
  type HeldFlags,
} from "../lib/gameFlags";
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

/** A pick that adds nothing: the Flag brush choosing the flag it paints. */
export interface FlagChoiceTarget extends PickTarget {
  level: FlagLevel;
  /** Takes the name of the row picked. */
  choose(name: string): void;
}

/** What the flag picker is open on: holders to add to, or a choice of name for no holder. */
export type FlagPickTarget = FlagTarget | FlagChoiceTarget;

/** Whether `target` only chooses a name. */
export function choosesOnly(target: FlagPickTarget): target is FlagChoiceTarget {
  return "choose" in target;
}

/** The holder a check of adding `name` to `target` asks about: the first that lacks it. */
function probeHolder(target: FlagTarget, name: string): FlagHolder | null {
  const each = target.holders.find((held) => !held.names.includes(name)) ?? target.holders[0];
  return each?.holder ?? null;
}

/**
 * The ops a check of the typed name `name` asks the core about. Adding asks the add to the first
 * holder that lacks it. A choice has no holder, so it asks both adding and removing the name on
 * the galaxy: the galaxy either holds it or not, so a name the core's rule takes passes one of
 * the two, and a name it refuses fails both.
 */
export function nameProbes(
  target: FlagPickTarget,
  name: string,
): { add: Op | null; remove: Op | null } {
  if (choosesOnly(target)) {
    const galaxy: FlagHolder = { kind: "galaxy" };
    return { add: addFlagOp(galaxy, name), remove: removeFlagOp(galaxy, name) };
  }
  const holder = probeHolder(target, name);
  return { add: holder === null ? null : addFlagOp(holder, name), remove: null };
}

/**
 * Why the core refuses the typed name, from its answers to `nameProbes`: undefined until it has
 * answered, null where it takes the name.
 */
export function nameRefusal(
  target: FlagPickTarget,
  add: string | null | undefined,
  remove: string | null | undefined,
): string | null | undefined {
  if (!choosesOnly(target)) return add;
  if (add === null || remove === null) return null;
  if (add === undefined || remove === undefined) return undefined;
  return add;
}

export interface FlagPickerState extends PickerState<FlagChip, FlagRow, FlagPickTarget> {
  /** The groups of the level last opened on, `null` until read. */
  groups: { level: FlagLevel; list: readonly FlagGroupCount[] } | null;
  /** The group each flag of the level opened on is named by, `null` until read. */
  grouped: { level: FlagLevel; names: ReadonlyMap<string, FlagGroupKind> } | null;
  /** The rows last read, shown while the next chip or search is read. */
  shown: readonly FlagRow[] | null;
  open(target: FlagPickTarget): void;
  /**
   * Adds `row` to each open holder that lacks it, and says so; for a choice, hands over its name
   * and closes, sending nothing.
   */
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
const rowReads = latest();

export const useFlagPickerStore = create<FlagPickerState>((set, get) => {
  const slice = pickerSlice<FlagChip, FlagRow, FlagPickTarget>(set, get, {
    keyOf: (target) => `${target.level}|${get().chip}|${get().query.trim()}`,
    read: (target) => readRows(target.level, get().chip, get().query.trim()),
    loggedAs: "flag choices",
  });
  const reload = () => {
    const target = get().target;
    if (target === null) return;
    const token = rowReads.next();
    void get()
      .load(target)
      .then(
        (list) => {
          if (rowReads.is(token) && stillOn(get(), target)) set({ shown: list });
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
      if (choosesOnly(target)) {
        get().close();
        target.choose(row.name);
        return;
      }
      const { holders } = target;
      const lacking = flagHolders(holders, row.name).lack;
      if ((await setFlagOn(holders, row.name, true, target.sends)) && stillOn(get(), target)) {
        const added =
          holders.length === 1
            ? t("status.flag_picker.added", { name: row.name })
            : t("status.flag_picker.added_to", {
                name: row.name,
                holders: msg(HOLDER_COUNTS[lacking[0].kind], { n: lacking.length }),
              });
        set({ added });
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
