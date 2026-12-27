/** A species' traits: their ops, what the page says of the ones it has, and the rows of the picker that adds them. */
import type { Op } from "../../generated/Op";
import type { SpeciesTraitKind } from "../../generated/SpeciesTraitKind";
import type { SpeciesTraitView } from "../../generated/SpeciesTraitView";
import type { SpeciesView } from "../../generated/SpeciesView";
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
import { traitWords } from "./leaderTraits";
import { listed } from "../text";
import { compareVersions, versionNumber } from "../version";

type TraitViews = ReadonlyMap<string, SpeciesTraitView>;

export const SPECIES_TRAIT_KINDS: Readonly<Record<SpeciesTraitKind, MessageKey>> = {
  positive: "entity.species.trait.positive",
  negative: "entity.leader.trait.negative",
  climate: "entity.species.trait.climate",
  other: "entity.leader.trait.basic",
};

/** The name of species trait `key`, or its key's words. */
export function speciesTraitName(key: string, views: TraitViews): string {
  return views.get(key)?.name ?? traitWords(key);
}

export function addSpeciesTraitOp(species: number, trait: string): Op {
  return { type: "AddSpeciesTrait", species, trait };
}

export function removeSpeciesTraitOp(species: number, trait: string): Op {
  return { type: "RemoveSpeciesTrait", species, trait };
}

/** Whether the game gives a species of `species`' class the trait back once it is gone. */
export function isPutBack(
  view: SpeciesTraitView | undefined,
  species: Pick<SpeciesView, "class">,
): boolean {
  return species.class !== null && view?.put_back_for.includes(species.class) === true;
}

const isPreference = (view: SpeciesTraitView) => view.climate?.type === "preference";

/** What to know about each of `species`' traits, by key, beside the others it has. */
export function traitNotes(
  { traits }: Pick<SpeciesView, "traits">,
  views: TraitViews,
): ReadonlyMap<string, string[]> {
  const has = [...new Set(traits)].flatMap((key) => views.get(key) ?? []);
  const severalClimates = has.filter(isPreference).length > 1;
  return new Map(
    has.map((view) => {
      const against = has.filter((other) => view.opposites.includes(other.key));
      const names = listed(
        against.map((other) => other.name),
        "and",
      );
      return [
        view.key,
        [
          ...(against.length === 0 ? [] : [t("entity.species.not_offered_with", { names })]),
          ...(severalClimates && isPreference(view) ? [t("entity.species.one_climate")] : []),
        ],
      ];
    }),
  );
}

/** The first version whose saves give every species a climate preference, robots included. */
const ALL_HAVE_PREFERENCE = "3.13";

/**
 * Whether `species`, in a save from `version`, has no climate preference though its class is
 * expected to have one. A trait the game data doesn't define may be one, so it settles nothing.
 */
export function lacksClimate(
  { traits, class: own }: Pick<SpeciesView, "traits" | "class">,
  views: TraitViews,
  version: string | null,
): boolean {
  const saved = versionNumber(version ?? "");
  if (own === null || saved === null || compareVersions(saved, ALL_HAVE_PREFERENCE) < 0) {
    return false;
  }
  if (traits.some((key) => views.get(key)?.climate !== null)) return false;
  return [...views.values()].some(
    ({ climate }) => climate?.type === "preference" && climate.expected_of.includes(own),
  );
}

/** A chip above the rows: every trait, or one kind. */
export type SpeciesTraitChip = "All" | Exclude<SpeciesTraitKind, "other">;

export const SPECIES_TRAIT_CHIPS: readonly ChipItem<SpeciesTraitChip>[] = [
  messageChip("All", "details.picker.chip_all"),
  messageChip("positive", "entity.species_picker.chip_positive"),
  messageChip("negative", "entity.trait_picker.chip_negative"),
  messageChip("climate", "entity.species_picker.chip_climate"),
];

/** One trait the picker offers. */
export interface SpeciesTraitPickRow extends PickRow {
  view: SpeciesTraitView;
  /** What stands under its name: what it does, else its kind. */
  effects: string[];
  /** The traits it excludes; `null` for none. */
  excludes: string | null;
  /** Those of them the species has; `null` for none. */
  clash: string | null;
  /** The trait points it takes or gives; `null` for a free one. */
  cost: string | null;
  /** The species has it. */
  held: boolean;
}

/** Every trait the game lists, by name. */
export function speciesTraitPickRows(
  defs: readonly SpeciesTraitView[],
  species: Pick<SpeciesView, "class" | "portrait" | "traits">,
): SpeciesTraitPickRow[] {
  const views: TraitViews = new Map(defs.map((view) => [view.key, view]));
  const has = new Set(species.traits);
  const rows = defs
    .filter((view) => !view.hidden)
    .map((view): SpeciesTraitPickRow => {
      const does = view.effects.flatMap(({ lines }) => lines.map(plainGameText));
      const excludes = (keys: readonly string[]) => {
        const names = [...new Set(keys.map((key) => speciesTraitName(key, views)))];
        return keys.length === 0
          ? null
          : t("entity.trait_picker.excludes", { names: listed(names, "and") });
      };
      return {
        view,
        label: view.name,
        usual:
          species.class === null ||
          !view.barred_classes.includes(species.class) ||
          view.portraits.includes(species.portrait),
        effects: does.length === 0 ? [t(SPECIES_TRAIT_KINDS[view.kind])] : does,
        excludes: excludes(view.opposites),
        clash: excludes(view.opposites.filter((key) => has.has(key))),
        cost: !view.cost ? null : t("entity.species_picker.points", { n: view.cost }),
        held: has.has(view.key),
        search: searchText([view.name, view.key, ...does]),
      };
    });
  return byLabel(rows);
}

/** The rows `chip` and `query` leave: those the game offers the species, then the others. */
export function speciesTraitPickSections(
  rows: readonly SpeciesTraitPickRow[],
  chip: SpeciesTraitChip,
  query: string,
): PickerSection<SpeciesTraitPickRow>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter(
    (row) => (chip === "All" || row.view.kind === chip) && row.search.includes(words),
  );
  return [
    { title: "", rows: matching.filter((row) => row.usual) },
    { title: t("entity.species_picker.not_offered"), rows: matching.filter((row) => !row.usual) },
  ].filter((section) => section.rows.length > 0);
}
