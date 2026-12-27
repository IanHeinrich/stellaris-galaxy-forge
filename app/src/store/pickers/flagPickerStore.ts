/**
 * The flag picker: the catalogue's groups for a level, and the rows the catalogue sends for the
 * chip and the search. On a page it adds with `AddFlag`, one Batch for several holders; for the
 * Flag brush it only chooses a name.
 */
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { FlagGroupCount } from "../../generated/FlagGroupCount";
import type { FlagHolder } from "../../generated/FlagHolder";
import type { FlagLevel } from "../../generated/FlagLevel";
import type { FlagRow } from "../../generated/FlagRow";
import type { Op } from "../../generated/Op";
import type { PickTarget } from "../../lib/details/picker";
import { msg, t } from "../../lib/i18n/index";
import { WAITING, type Read } from "../../lib/read";
import {
  chipGroup,
  groupsByName,
  ROW_GROUPS,
  type FlagChip,
  type FlagGroupKind,
  type FlagPickRow,
} from "../../lib/flagPicker";
import {
  addFlagOp,
  flagHolders,
  HOLDER_COUNTS,
  removeFlagOp,
  type HeldFlags,
} from "../../lib/gameFlags";
import { setFlagOn, type FlagSends } from "../flagStore";
import { useGameDataStore } from "../gameDataStore";
import { heldRead } from "./heldRead";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";

/** What the flag picker adds to: one holder, or several of one kind, each that lacks the flag. */
export interface FlagTarget extends PickTarget {
  holders: readonly HeldFlags[];
  /** What the one holder is called; `null` for several and for the galaxy. */
  name: string | null;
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
  /** The groups of the level opened on, whose chips narrow the rows. */
  groups: Read<readonly FlagGroupCount[]>;
  /** The group each flag of the level opened on is named by. */
  grouped: Read<ReadonlyMap<string, FlagGroupKind>>;
  /** Reads the groups again after a read that failed. */
  readGroups(): void;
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

/** The group of each flag `groups` counts, by its name. */
async function readGrouped(
  level: FlagLevel,
  groups: readonly FlagGroupCount[],
): Promise<ReadonlyMap<string, FlagGroupKind>> {
  const kinds = ROW_GROUPS.filter((kind) => groups.some(({ group }) => group.kind === kind));
  const lists = await Promise.all(kinds.map((kind) => ipc.getFlagsIn(level, { kind })));
  return groupsByName(new Map(kinds.map((kind, i) => [kind, lists[i].map((row) => row.name)])));
}

export const useFlagPickerStore = create<FlagPickerState>((set, get) => {
  const slice = pickerSlice<FlagChip, FlagRow, FlagPickTarget>(set, get, {
    keyOf: (target) => `${target.level}|${get().chip}|${get().query.trim()}`,
    read: (target) => readRows(target.level, get().chip, get().query.trim()),
  });
  const versioned = (level: FlagLevel) => `${useGameDataStore.getState().version}|${level}`;
  const groupings = heldRead(
    ({ level, groups }: { level: FlagLevel; groups: readonly FlagGroupCount[] }) =>
      readGrouped(level, groups),
    ({ level }) => versioned(level),
    (grouped: Read<ReadonlyMap<string, FlagGroupKind>>) => set({ grouped }),
  );
  const groupReads = heldRead(
    (level: FlagLevel) => ipc.getFlagGroups(level),
    versioned,
    (groups: Read<readonly FlagGroupCount[]>) => set({ groups }),
  );
  /** Reads the groups of `target`'s level; with `keep`, those held stay until the new ones land. */
  const readGroups = async ({ level }: FlagPickTarget, keep = false): Promise<void> => {
    await groupReads.read(level, keep);
    const { target, groups } = get();
    if (target?.level === level && groups.kind === "ready") {
      await groupings.read({ level, groups: groups.value }, keep);
    }
  };
  return {
    ...slice,
    groups: WAITING,
    grouped: WAITING,

    setQuery(query) {
      set({ query });
      void get().readChoices();
    },

    setChip(chip) {
      set({ chip });
      void get().readChoices();
    },

    readGroups() {
      const { target } = get();
      if (target !== null) void readGroups(target);
    },

    async open(target) {
      if (get().target?.level !== target.level) groupings.clear();
      await Promise.all([slice.open(target), readGroups(target)]);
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
        get().say(added, row.name);
      }
    },

    noteGameData() {
      const { target } = get();
      if (target === null) {
        groupReads.clear();
        groupings.clear();
      }
      slice.noteGameData();
      if (get().target !== null) void readGroups(get().target!, true);
    },

    close() {
      groupReads.drop();
      groupings.drop();
      slice.close();
    },

    reset() {
      groupReads.clear();
      groupings.clear();
      slice.reset();
    },
  };
});
