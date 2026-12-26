/**
 * The flag picker on a page: its chips, one per catalogue group, the rows the catalogue sends for
 * the search, with a row for a name the catalogue does not know, and the line under each.
 */
import type { FlagGroup } from "../generated/FlagGroup";
import type { FlagGroupCount } from "../generated/FlagGroupCount";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import { messageChip, type ChipItem, type ChipMenu, type PickerSection } from "./details/picker";
import { NOTHING_SETS_IT } from "./gameFlags";
import { t, type MessageKey } from "./i18n";
import { listed } from "./text";

/** A chip above the rows: every flag, one group, or one mod's. */
export type FlagChip = "All" | Exclude<FlagGroup["kind"], "mod"> | `mod:${string}`;

/** A catalogue group that is not a mod's. */
export type FlagGroupKind = Exclude<FlagGroup["kind"], "mod">;

const GROUP_LABELS: Readonly<Record<FlagGroupKind, MessageKey>> = {
  precursor_regions: "edits.flag_picker.group_precursor_regions",
  spawn_markers: "edits.flag_picker.group_spawn_markers",
  set_by_event: "edits.flag_picker.group_set_by_event",
  only_tested: "edits.flag_picker.group_only_tested",
};

/** What a row says of the group it is in. */
const GROUP_ROW_WORDS: Readonly<Record<FlagGroupKind, MessageKey>> = {
  precursor_regions: "edits.flag_picker.row_precursor_region",
  spawn_markers: "edits.flag_picker.row_spawn_marker",
  set_by_event: "edits.flag_picker.group_set_by_event",
  only_tested: "edits.flag_picker.group_only_tested",
};

/** The groups a row is named by, the first that holds it winning. */
export const ROW_GROUPS: readonly FlagGroupKind[] = [
  "precursor_regions",
  "spawn_markers",
  "set_by_event",
  "only_tested",
];

/** Each name in `lists`, a group's names each, under the first of `ROW_GROUPS` that holds it. */
export function groupsByName(
  lists: ReadonlyMap<FlagGroupKind, readonly string[]>,
): Map<string, FlagGroupKind> {
  const byName = new Map<string, FlagGroupKind>();
  for (const kind of ROW_GROUPS) {
    for (const name of lists.get(kind) ?? []) if (!byName.has(name)) byName.set(name, kind);
  }
  return byName;
}

const MOD_PREFIX = "mod:";

export function groupChip(group: FlagGroup): FlagChip {
  return group.kind === "mod" ? `${MOD_PREFIX}${group.name}` : group.kind;
}

/** The group `chip` narrows the rows to; `null` for every flag. */
export function chipGroup(chip: FlagChip): FlagGroup | null {
  if (chip === "All") return null;
  if (chip.startsWith(MOD_PREFIX)) return { kind: "mod", name: chip.slice(MOD_PREFIX.length) };
  return { kind: chip as Exclude<FlagGroup["kind"], "mod"> };
}

const MOD_MENU: ChipMenu<FlagChip> = {
  label: "edits.flag_picker.mod_menu",
  any: messageChip("All", "edits.flag_picker.mod_any"),
};

/** All, then each group the level has with its count, the mods' in one drop-down. */
export function flagChips(groups: readonly FlagGroupCount[]): ChipItem<FlagChip>[] {
  return [
    messageChip("All", "edits.flag_picker.chip_all"),
    ...groups.map(({ group, count }): ChipItem<FlagChip> =>
      group.kind === "mod"
        ? { chip: groupChip(group), text: group.name, menu: MOD_MENU, count }
        : { ...messageChip<FlagChip>(group.kind, GROUP_LABELS[group.kind]), count },
    ),
  ];
}

/** One flag the picker offers. */
export interface FlagPickRow {
  key: string;
  level: FlagLevel;
  name: string;
  /** What the catalogue calls it, where that is not its name. */
  label: string | null;
  /** Under the name: its group, its label and where it comes from. */
  line: string;
  /** Where the catalogue found it: "base game", or the mods. Empty for a name it does not list. */
  from: string;
  /** How many systems of the open galaxy have it; `null` for a flag of anything else. */
  systems: number | null;
  /** The holder has it, so an add would change nothing. */
  held: boolean;
  /** Typed in the search, and not one the catalogue lists. */
  free: boolean;
  /** Why the core would refuse to add it; `null` where it would not, unknown until it answers. */
  refusal: string | null | undefined;
  /** The precursor colour index of a region flag; `null` for any other. */
  region: number | null;
}

/**
 * Whether the picker offers `row` to add: a name the scripts build when they run, a
 * `$parameter$`, a `name@scope` or an unresolved `@variable`, is not a flag a holder carries.
 */
export function addableFlag(row: FlagRow): boolean {
  return row.template === null;
}

/** How many rows the picker lists before it asks for a search. */
export const FLAG_ROWS_SHOWN = 200;

/** Where a flag comes from, as a player names it. */
function sourceName(source: string): string {
  return source === "vanilla" ? t("edits.flag_picker.base_game") : source;
}

/** The line under a catalogue row's name: "Spawn marker · base game". */
function rowLine(row: FlagRow, group: FlagGroupKind | undefined, from: string): string {
  return [
    group === undefined ? null : t(GROUP_ROW_WORDS[group]),
    row.label === row.name ? null : row.label,
    from,
  ]
    .filter((part) => part !== null && part !== "")
    .join(" · ");
}

/** What the rows are read for: the holder's flags, the search, and the region flags' places. */
export interface FlagRowsFor {
  held: ReadonlySet<string>;
  query: string;
  chip: FlagChip;
  regions: ReadonlyMap<string, number>;
  /** How many systems have each flag, for a system's flags; `null` for any other's. */
  systems: ReadonlyMap<string, number> | null;
  /** The group each name is in, as `groupsByName` reads them. */
  groups: ReadonlyMap<string, FlagGroupKind>;
  /** Why the core would refuse the typed name, `null` where it takes it, unknown until it answers. */
  freeRefusal: string | null | undefined;
}

/**
 * The picker's rows for the catalogue's `rows`, null while they are read and where they couldn't
 * be: under All, the typed name first where the catalogue lists no flag of that name, then the
 * rows as the catalogue ordered them.
 */
export function flagPickRows(
  level: FlagLevel,
  rows: readonly FlagRow[] | null,
  at: FlagRowsFor,
): FlagPickRow[] {
  const systems = (name: string) => at.systems && (at.systems.get(name) ?? 0);
  const known = (rows ?? []).filter(addableFlag).map((row): FlagPickRow => {
    const from = listed(row.sources.map(sourceName), "comma");
    return {
      key: row.name,
      level,
      name: row.name,
      label: row.label === row.name ? null : row.label,
      line: rowLine(row, at.groups.get(row.name), from),
      from,
      systems: systems(row.name),
      held: at.held.has(row.name),
      free: false,
      refusal: null,
      region: at.regions.get(row.name) ?? null,
    };
  });
  const name = at.query.trim();
  if (at.chip !== "All" || name === "" || rows?.some((row) => row.name === name)) return known;
  const refusal = at.held.has(name) ? null : at.freeRefusal;
  const free: FlagPickRow = {
    key: `free:${name}`,
    level,
    name,
    label: null,
    line: refusal ?? (rows === null ? "" : t(NOTHING_SETS_IT)),
    from: "",
    systems: systems(name),
    held: at.held.has(name),
    free: true,
    refusal,
    region: null,
  };
  return [free, ...known];
}

/** The rows the list shows, as one list: the first `FLAG_ROWS_SHOWN`. */
export function flagSections(rows: readonly FlagPickRow[]): PickerSection<FlagPickRow>[] {
  return rows.length === 0 ? [] : [{ title: "", rows: rows.slice(0, FLAG_ROWS_SHOWN) }];
}

/** The line over a list cut short, or `null` for one shown whole. */
export function flagsShownLine(count: number): string | null {
  return count > FLAG_ROWS_SHOWN
    ? t("edits.flag_picker.shown_line", { shown: FLAG_ROWS_SHOWN, n: count })
    : null;
}

export const CHECKING: MessageKey = "edits.flag_picker.checking";

/** What a row's button says and does, worded `verb`. */
export function flagButton(
  row: FlagPickRow,
  verb: "Add" | "Paint" = "Add",
): { text: string; title: string; disabled: boolean } {
  if (row.held) {
    return {
      text: t("edits.flag_picker.has_it"),
      title: t("edits.flag_picker.has_it_title"),
      disabled: true,
    };
  }
  const text = t(verb === "Add" ? "edits.flag_picker.verb_add" : "edits.flag_picker.verb_paint");
  if (row.refusal === undefined) return { text, title: t(CHECKING), disabled: true };
  if (row.refusal !== null) return { text, title: row.refusal, disabled: true };
  const title = t(
    verb === "Add" ? "edits.flag_picker.add_title" : "edits.flag_picker.paint_title",
    { name: row.name },
  );
  return { text, title, disabled: false };
}
