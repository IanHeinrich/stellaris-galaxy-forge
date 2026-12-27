/**
 * What a planet's pickers and fields share: the body they edit and the adapter that writes to it,
 * the chips every picker starts with, the search, and the usual rows first under All.
 */
import type { LineBody } from "./orbitLines";
import type { Bounds } from "../../generated/Bounds";
import type { DigSiteChoice } from "../../generated/DigSiteChoice";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { StarClassView } from "../../generated/StarClassView";
import { t, wordingText, type MessageKey, type Wording } from "../i18n";
import { EDGE_PX, type Rect } from "../menuAim";
import { listed } from "../text";

/** The chips every picker starts with: every row, and the rows usual for the planet. */
export type CommonChip = "All" | "Usual";

/** A chip and what it says: a message, or a name the game or the save gives. */
export type ChipItem<C extends string> = Wording & {
  chip: C;
  /** The drop-down it is a choice in, in place of a chip of its own. */
  menu?: ChipMenu<C>;
  /** How many choices it holds, where the rows read so far can't say. */
  count?: number;
};

/** A chip whose label is the message `label`. */
export function messageChip<C extends string>(
  chip: C,
  label: MessageKey,
  menu?: ChipMenu<C>,
): ChipItem<C> {
  return menu === undefined ? { chip, label } : { chip, label, menu };
}

/** A drop-down on the chip line holding a run of choices: what it is called, and its first choice. */
export interface ChipMenu<C extends string> {
  label: MessageKey;
  /** The choice that leaves the rows unnarrowed by the drop-down. */
  any: ChipItem<C>;
}

/** One place on the chip line: a chip, or a drop-down with its choices. */
export type ChipPlace<C extends string> =
  { chip: ChipItem<C> } | { menu: ChipMenu<C>; choices: ChipItem<C>[] };

/** `chips` as the chip line shows them: each drop-down's choices in one place, where its first was. */
export function chipLine<C extends string>(chips: readonly ChipItem<C>[]): ChipPlace<C>[] {
  const line: ChipPlace<C>[] = [];
  for (const chip of chips) {
    if (chip.menu === undefined) {
      line.push({ chip });
      continue;
    }
    const held = line.find((place) => "menu" in place && place.menu === chip.menu);
    if (held !== undefined && "menu" in held) held.choices.push(chip);
    else line.push({ menu: chip.menu, choices: [chip] });
  }
  return line;
}

export const COMMON_CHIPS: readonly ChipItem<CommonChip>[] = [
  messageChip("All", "details.picker.chip_all"),
  messageChip("Usual", "details.picker.chip_usual"),
];

/** What the shared filtering reads of a row. */
export interface PickRow {
  label: string;
  /** Usual for the planet, so listed first under All. */
  usual: boolean;
  /** What the search matches, lower case. */
  search: string;
}

/** A heading and the rows under it; the heading is empty for a single list. */
export interface PickerSection<R> {
  title: string;
  rows: R[];
}

export const USUAL_TITLE: MessageKey = "details.picker.usual_title";
export const EVERYTHING_ELSE: MessageKey = "details.picker.everything_else";

/** A chip's label, or the chip itself where `chips` has none for it. */
export function chipLabel<C extends string>(chips: readonly ChipItem<C>[], chip: C): string {
  const found = chips.find((each) => each.chip === chip);
  return found === undefined ? chip : wordingText(found);
}

/** How many effects a row names before it counts the rest. */
export const ROW_EFFECTS = 2;

/** `line` with `effect` after it, a comma between them unless `line` ends as a sentence. */
function joined(line: string, effect: string): string {
  return /[.。]$/.test(line) ? `${line} ${effect}` : listed([line, effect], "comma");
}

/** A row's effects: the first two, joined, and "+N more" for the rest; empty for none. */
export function effectSummary(effects: readonly string[]): { shown: string; more: string | null } {
  const rest = effects.length - ROW_EFFECTS;
  return {
    shown: effects.length === 0 ? "" : effects.slice(0, ROW_EFFECTS).reduce(joined),
    more: rest > 0 ? t("details.picker.more_effects", { n: String(rest) }) : null,
  };
}

/** The side card's width, the same for every row so it keeps its size as the rows change. */
export const PICKER_CARD_WIDTH = 260;
/** The space between the side card and the picker. */
const PICKER_CARD_GAP = 6;

/**
 * Where the side card of `height` goes: left of `picker`, its top level with the row's at `rowTop`,
 * kept inside a window `viewportHeight` tall. `null` where the window has no room left of the
 * picker, and the card goes under the list.
 */
export function pickerCardPlace(
  picker: Rect,
  rowTop: number,
  height: number,
  viewportHeight: number,
): { left: number; top: number } | null {
  const left = picker.left - PICKER_CARD_GAP - PICKER_CARD_WIDTH;
  if (left < EDGE_PX) return null;
  const lowest = viewportHeight - EDGE_PX - height;
  return { left, top: Math.max(EDGE_PX, Math.min(rowTop, lowest)) };
}

/** A stretch of the window from top to bottom, in pixels. */
export interface Span {
  top: number;
  bottom: number;
}

/**
 * The part of `row` that shows inside every one of `clips`, the boxes that scroll it; `null` when
 * one of them has scrolled it out of sight.
 */
export function visibleSpan(row: Span, clips: readonly Span[]): Span | null {
  const top = Math.max(row.top, ...clips.map((c) => c.top));
  const bottom = Math.min(row.bottom, ...clips.map((c) => c.bottom));
  return bottom > top ? { top, bottom } : null;
}

/** What the search matches of a row: `parts`, lower case. */
export function searchText(parts: readonly string[]): string {
  return parts.join(" ").toLowerCase();
}

/** `rows` sorted by name, in place. */
export function byLabel<R extends PickRow>(rows: R[]): R[] {
  return rows.sort((a, b) => a.label.localeCompare(b.label));
}

/**
 * The rows `chip` and `query` leave, as the list shows them: under All, the usual ones first, then
 * everything else, titled `restAlone` when none is usual; under any other chip, one list.
 * `inChip` says whether a row stays under a chip of the picker's own. `restAlone` is that title's
 * text, in the language shown.
 */
export function pickerSections<R extends PickRow, C extends string>(
  rows: readonly R[],
  chip: C,
  query: string,
  inChip: (row: R, chip: C) => boolean,
  restAlone: string,
): PickerSection<R>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter((row) => words === "" || row.search.includes(words));
  if (chip === "All") {
    const usual = matching.filter((row) => row.usual);
    return [
      { title: t(USUAL_TITLE), rows: usual },
      {
        title: usual.length > 0 ? t(EVERYTHING_ELSE) : restAlone,
        rows: matching.filter((row) => !row.usual),
      },
    ].filter((section) => section.rows.length > 0);
  }
  const left = matching.filter((row) => (chip === "Usual" ? row.usual : inChip(row, chip)));
  return left.length === 0 ? [] : [{ title: "", rows: left }];
}

/**
 * `sections` with the rows `query` finds in one of their names first, each under its own heading, then those
 * it finds by anything else under one. As they were where the search finds only one of the two.
 */
export function nameFirst<R>(
  sections: readonly PickerSection<R>[],
  query: string,
  namesOf: (row: R) => readonly string[],
): readonly PickerSection<R>[] {
  const words = query.trim().toLowerCase();
  if (words === "") return sections;
  const named = (row: R) => namesOf(row).some((name) => name.toLowerCase().includes(words));
  const first = sections
    .map(({ title, rows }) => ({ title, rows: rows.filter(named) }))
    .filter(({ rows }) => rows.length > 0);
  const others = sections.flatMap(({ rows }) => rows.filter((row) => !named(row)));
  if (first.length === 0 || others.length === 0) return sections;
  return [...first, { title: t("details.picker.other_matches"), rows: others }];
}

/** A field's row: its key, its label and the header it sits under, where it has one. */
export interface GroupedRow {
  key: string;
  label: string;
  group?: string;
}

/** What a source gives each kind of row it lists, and takes back to remove that row. */
export interface RowRefs {
  deposit: unknown;
  modifier: unknown;
  digSite: unknown;
}

/** A body as a source finds it: the system it is in, where known, and its id. */
export interface PlanetBody {
  system: number | null;
  id: number;
  /** What its orbit line field reads of it; without it, that field writes nothing. */
  line?: LineBody;
}

/** A system and its star bodies, as a star type edit reads them. */
export interface StarSystem {
  id: number;
  star_class: string;
  bodies: readonly { id: number; class: string }[];
}

/** How a planet looks, apart from its class. */
export interface PlanetLook {
  /** The model it has in place of its class's own; null for the class's. */
  model: string | null;
  /** The landscape it has in place of its class's own; null for the class's. */
  landscape: string | null;
  ring: boolean;
}

/**
 * How one source edits a body: its fields, its removal, and its deposits, modifiers, dig site and
 * anomaly. Each edit resolves `false` where nothing was written.
 */
export interface PlanetEditAdapter<R extends RowRefs = RowRefs> {
  /** Whether a size may be a range the game draws from; without, a range is refused. */
  ranges: boolean;
  /** Whether a modifier it adds can run out after some days; without, every add is permanent. */
  timedModifiers: boolean;
  /** Renames the body from `current` to `text`, trimmed; nothing for an empty or unchanged name. */
  rename(text: string, current: string): Promise<boolean>;
  /** Gives the body `size` in place of `current`; nothing for one under 1, fractional or unchanged. */
  setSize(size: Bounds, current: number): Promise<boolean>;
  /** Makes the body of class `current` into `key`; nothing when unchanged or either is unknown. */
  setClass(
    key: string,
    current: string,
    planetClasses: ReadonlyMap<string, PlanetClassView>,
  ): Promise<boolean>;
  /**
   * Gives the body, named `name`, the parts of its look in `look` that differ from `current`, as
   * one edit; nothing when none does.
   */
  setLook(name: string, look: Partial<PlanetLook>, current: PlanetLook): Promise<boolean>;
  /** Gives the body the landscape `key`, or takes `current` off back to its class's; nothing when unchanged. */
  setLandscape(key: string, current: string | null): Promise<boolean>;
  /** Keeps a line at the body's orbit, or drops the one it keeps; nothing when it already is so. */
  setKeptLine(keep: boolean): Promise<boolean>;
  /**
   * Turns the star body into `planetClass`. The system's star class, which draws its map icon and
   * applies its modifier, follows when some class has the stars it leaves.
   */
  setStarType(
    planetClass: string,
    system: StarSystem,
    starClasses: ReadonlyMap<string, StarClassView>,
  ): Promise<boolean>;
  /** Deletes the body, named `name`, with its moons, once the user confirms. */
  remove(name: string, moon: boolean): Promise<boolean>;
  /** Removes the colony on the body, named `name`, once the user confirms; the body stays. */
  removeColony(name: string): Promise<boolean>;
  addDeposit(key: string): Promise<boolean>;
  removeDeposit(ref: R["deposit"]): Promise<boolean>;
  /** Adds `choice` for `days`, or for ever when `null`. */
  addModifier(choice: ModifierChoice, days: number | null): Promise<boolean>;
  removeModifier(ref: R["modifier"]): Promise<boolean>;
  /** Adds the anomaly category `category`. */
  addAnomaly(category: string): Promise<boolean>;
  removeAnomaly(): Promise<boolean>;
  addDigSite(choice: DigSiteChoice): Promise<boolean>;
  removeDigSite(ref: R["digSite"]): Promise<boolean>;
}

/** The anomaly a body holds, and the countries that have found it where its source knows. */
export interface HeldAnomaly {
  /** The anomaly category's key, which is also its localisation key. */
  category: string;
  /** `null` where the source keeps no finders. */
  foundBy: readonly number[] | null;
}

/** What a picker adds to: a body, several bodies, or a system. */
export interface PickTarget {
  /** Tells one target from another across documents and systems, as `<kind>:<system>:<id>`. */
  key: string;
}

/** The body a picker adds to: what its choices are read for, and how it is edited. */
export interface PickerTarget<R extends RowRefs = RowRefs> extends PickTarget {
  /** What names the body; without it, the target is several. */
  body?: Pick<PlanetSummary, "name" | "name_key" | "class" | "moon">;
  planetClass: string | null;
  size: number | null;
  moon: boolean;
  /** Its deposit types, one entry per deposit. */
  deposits: readonly string[];
  /** The modifiers and planet features it has. */
  modifiers: readonly string[];
  /** The anomaly it holds; `null` for none. */
  anomaly: HeldAnomaly | null;
  /**
   * Set on a target of several bodies: the modifiers and features each planet among them has,
   * so the modifier picker can count the planets an add reaches.
   */
  spread?: readonly (readonly string[])[];
  /** How many bodies a deposit is added to, on a target of several. */
  planets?: number;
  /** What the game will take away for a deposit of type `key`, for the player to confirm. */
  addWarnings?(key: string): readonly string[];
  edits: PlanetEditAdapter<R>;
}
