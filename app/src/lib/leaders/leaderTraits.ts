/** A leader's traits: the ops that add and remove one, and the rows of the picker that adds them. */
import type { EmpireKind } from "../../generated/EmpireKind";
import type { LeaderClassView } from "../../generated/LeaderClassView";
import type { LeaderTraitKind } from "../../generated/LeaderTraitKind";
import type { LeaderTraitView } from "../../generated/LeaderTraitView";
import type { LeaderView } from "../../generated/LeaderView";
import type { Op } from "../../generated/Op";
import type { TraitAudience } from "../../generated/TraitAudience";
import {
  byLabel,
  messageChip,
  searchText,
  type ChipItem,
  type PickerSection,
  type PickRow,
} from "../details/picker";
import { plainGameText } from "../gameText";
import { t, type MessageKey } from "../i18n";
import { classWords } from "./leaders";
import { readableKey } from "../names";
import { listed } from "../text";

type TraitViews = ReadonlyMap<string, LeaderTraitView>;

export const TRAIT_KINDS: Readonly<Record<LeaderTraitKind, MessageKey>> = {
  basic: "entity.leader.trait.basic",
  veteran: "entity.leader.trait.veteran",
  subclass: "entity.leader.trait.subclass",
  destiny: "entity.leader.trait.destiny",
  negative: "entity.leader.trait.negative",
};

/** Whom some of a trait's effects are for. */
export const TRAIT_WHO: Readonly<Record<TraitAudience, MessageKey>> = {
  ruler: "entity.leader.trait_when.ruler",
  gestalt: "entity.leader.trait_when.gestalt",
  hive_mind: "entity.leader.trait_when.hive_mind",
  wilderness: "entity.leader.trait_when.wilderness",
  machine: "entity.leader.trait_when.machine",
  machine_intelligence: "entity.leader.trait_when.machine_intelligence",
  individual_machine: "entity.leader.trait_when.individual_machine",
  nomadic: "entity.leader.trait_when.nomadic",
};

/** Whom they are not for. */
export const TRAIT_EXCEPT: Readonly<Record<TraitAudience, MessageKey>> = {
  ruler: "entity.leader.trait_except.ruler",
  gestalt: "entity.leader.trait_except.gestalt",
  hive_mind: "entity.leader.trait_except.hive_mind",
  wilderness: "entity.leader.trait_except.wilderness",
  machine: "entity.leader.trait_except.machine",
  machine_intelligence: "entity.leader.trait_except.machine_intelligence",
  individual_machine: "entity.leader.trait_except.individual_machine",
  nomadic: "entity.leader.trait_except.nomadic",
};

/** A trait's name for when the game data doesn't define it: its key's words. */
export function traitWords(key: string): string {
  return readableKey(key.replace(/^(leader_)?trait_/, ""));
}

/** The op that gives `leader` trait `view`, in place of whichever of its lower tiers they have. */
export function addLeaderTraitOp(leader: number, view: LeaderTraitView): Op {
  const op = { type: "AddLeaderTrait" as const, leader, trait: view.key };
  return view.replaces.length === 0 ? op : { ...op, replaces: view.replaces };
}

export function removeLeaderTraitOp(leader: number, trait: string): Op {
  return { type: "RemoveLeaderTrait", leader, trait };
}

/** A chip above the rows: every trait, or one kind. */
export type TraitChip = "All" | LeaderTraitKind;

const KIND_CHIPS: Readonly<Record<LeaderTraitKind, MessageKey>> = {
  basic: "entity.trait_picker.chip_basic",
  veteran: "entity.trait_picker.chip_veteran",
  subclass: "entity.trait_picker.chip_subclass",
  destiny: "entity.trait_picker.chip_destiny",
  negative: "entity.trait_picker.chip_negative",
};

export const TRAIT_CHIPS: readonly ChipItem<TraitChip>[] = [
  messageChip("All", "details.picker.chip_all"),
  ...Object.entries(KIND_CHIPS).map(([kind, label]) => messageChip(kind as TraitChip, label)),
];

/** One trait the picker offers, with its levels where it has some. */
export interface TraitPickRow extends PickRow {
  /** Its lowest level's key, which tells it from other traits. */
  family: string;
  /** Its levels, lowest first; one for a trait without any. */
  levels: readonly LeaderTraitView[];
  /** The level picked, which is what an add gives. */
  view: LeaderTraitView;
  /** Whether the leader has that level already, or a higher one. */
  held: "this" | "higher" | null;
  /** The class of the leader it is offered to. */
  leaderClass: string;
  /** The kind of empire they work for, `null` where it can't be told. */
  empire: EmpireKind | null;
  /** The heading it stands under: its mod, else the leader's class or the others. */
  group: string;
  /** The classes it is for, where the leader's isn't one, and the traits they have against it. */
  tags: string[];
  /** What the card warns of: the level it replaces, every trait it excludes, and its DLC. */
  facts: string[];
}

/** `defs` by the trait they are a level of, each trait's levels lowest first. */
function traitFamilies(defs: readonly LeaderTraitView[]): Map<string, LeaderTraitView[]> {
  const families = new Map<string, LeaderTraitView[]>();
  for (const view of defs) {
    const family = view.replaces.at(-1) ?? view.key;
    families.set(family, [...(families.get(family) ?? []), view]);
  }
  for (const levels of families.values()) {
    levels.sort((a, b) => a.replaces.length - b.replaces.length);
  }
  return families;
}

/**
 * Every trait as a row, by name. Each shows the level `picked` holds for its family, else the one
 * after the level `leader` has.
 */
export function traitPickRows(
  defs: readonly LeaderTraitView[],
  leader: Pick<LeaderView, "class" | "traits">,
  empire: EmpireKind | null,
  classes: ReadonlyMap<string, LeaderClassView>,
  picked: ReadonlyMap<string, string>,
): TraitPickRow[] {
  const views: TraitViews = new Map(defs.map((view) => [view.key, view]));
  const has = new Set(leader.traits);
  const names = (keys: readonly string[]) =>
    listed([...new Set(keys.map((key) => views.get(key)?.name ?? traitWords(key)))], "and");
  const own = t("entity.trait_picker.class_title", { class: classWords(leader.class, classes) });
  const rows = [...traitFamilies(defs)].map(([family, levels]): TraitPickRow => {
    const top = levels.map(({ key }) => has.has(key)).lastIndexOf(true);
    const chosen = levels.findIndex(({ key }) => key === picked.get(family));
    const at = chosen >= 0 ? chosen : Math.min(top + 1, levels.length - 1);
    const view = levels[at];
    const usual = levels.some((level) => level.classes.includes(leader.class));
    const of = view.classes.map((key) => classWords(key, classes));
    const replaced = view.replaces.filter((key) => has.has(key));
    const against = view.opposites.filter((key) => has.has(key));
    // A trait against another is against its higher levels too, which go without saying.
    const excluded = view.opposites.filter(
      (key) => !views.get(key)?.replaces.some((each) => view.opposites.includes(each)),
    );
    const tags = [
      usual ? "" : listed(of, "comma"),
      against.length === 0 ? "" : t("entity.trait_picker.excludes", { names: names(against) }),
    ];
    const facts = [
      replaced.length === 0 ? "" : t("entity.trait_picker.replaces", { names: names(replaced) }),
      excluded.length === 0 ? "" : t("entity.trait_picker.excludes", { names: names(excluded) }),
      view.dlcs.length === 0
        ? ""
        : t("entity.trait_picker.needs_dlc", { dlc: listed(view.dlcs, "and") }),
    ];
    return {
      family,
      levels,
      view,
      held: at === top ? "this" : at < top ? "higher" : null,
      leaderClass: leader.class,
      empire,
      group: view.source ?? (usual ? own : t("entity.trait_picker.other_classes")),
      label: view.name,
      usual,
      tags: tags.filter(Boolean),
      facts: facts.filter(Boolean),
      search: searchText([
        ...levels.flatMap(({ name, key, effects }) => [
          name,
          key,
          ...effects.flatMap(({ lines }) => lines.map(plainGameText)),
        ]),
        ...of,
      ]),
    };
  });
  return byLabel(rows);
}

/** The key of the level `by` from the one `row` shows; `null` past its first and last. */
export function traitLevelBy({ levels, view }: TraitPickRow, by: number): string | null {
  return levels[levels.indexOf(view) + by]?.key ?? null;
}

/**
 * The rows `chip` and `query` leave: the base game's for the leader's class, then for the other
 * classes, then each mod's under its name, those for the class first.
 */
export function traitPickSections(
  rows: readonly TraitPickRow[],
  chip: TraitChip,
  query: string,
): PickerSection<TraitPickRow>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter(
    (row) =>
      (chip === "All" || row.levels.some(({ kind }) => kind === chip)) &&
      row.search.includes(words),
  );
  const from = (source: string | null, usual: boolean) =>
    matching.filter((row) => row.view.source === source && row.usual === usual);
  const mods = [...new Set(matching.flatMap((row) => row.view.source ?? []))];
  return [
    from(null, true),
    from(null, false),
    ...mods
      .sort((a, b) => a.localeCompare(b))
      .map((mod) => [...from(mod, true), ...from(mod, false)]),
  ]
    .filter((group) => group.length > 0)
    .map((group) => ({ title: group[0].group, rows: group }));
}
