import type { EmpireKind } from "../../../../generated/EmpireKind";
import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import type { SpeciesTraitView } from "../../../../generated/SpeciesTraitView";
import type { TraitEffectsView } from "../../../../generated/TraitEffectsView";
import { t } from "../../../../lib/i18n";
import { TRAIT_EXCEPT, TRAIT_KINDS, TRAIT_WHO } from "../../../../lib/leaders/leaderTraits";
import { SPECIES_TRAIT_KINDS } from "../../../../lib/leaders/speciesTraits";
import type { CardItem } from "../../HoverCard";

function effectsHeading({ heading, who, except, per_level }: TraitEffectsView): string | null {
  const parts = [
    ...(heading === null ? [] : [heading]),
    ...who.map((audience) => t(TRAIT_WHO[audience])),
    ...except.map((audience) => t(TRAIT_EXCEPT[audience])),
    ...(per_level ? [t("entity.leader.trait_per_level")] : []),
  ];
  if (parts.length === 0) return null;
  return parts.reduce((place, when) => t("entity.leader.trait_place_and_when", { place, when }));
}

function card(
  view: Pick<LeaderTraitView, "name" | "description">,
  category: string,
  groups: readonly TraitEffectsView[],
  note: string | undefined,
): CardItem {
  return {
    label: view.name,
    sections: groups.map((group) => ({ heading: effectsHeading(group), lines: group.lines })),
    effects: [],
    category,
    note,
    description: view.description ?? undefined,
  };
}

/** What a trait's card says on a species' page and in its picker. */
export function speciesTraitCard(view: SpeciesTraitView): CardItem {
  const note = view.unlisted ? t("entity.species.trait_unlisted") : undefined;
  return card(view, t(SPECIES_TRAIT_KINDS[view.kind]), view.effects, note);
}

/**
 * What a trait's card says beside the chosen leader and in the pickers, with what it does for a leader
 * of `leaderClass`, or for the first class that can have it where that one can't, in an `empire` of
 * that kind, or in every kind where it is `null`.
 */
export function traitCard(
  view: LeaderTraitView,
  leaderClass: string,
  empire: EmpireKind | null,
): CardItem {
  const kind = t(TRAIT_KINDS[view.kind]);
  const { tier } = view;
  const shownClass = view.classes.includes(leaderClass) ? leaderClass : view.classes[0];
  const shown = ({ effects, unlisted }: Pick<LeaderTraitView, "effects" | "unlisted">) => ({
    groups: effects.filter(({ classes }) => classes.includes(shownClass)),
    more: unlisted.includes(shownClass),
  });
  const every = shown(view);
  const own = view.per_empire.find(({ empires }) => empire !== null && empires.includes(empire));
  const { groups, more } = own === undefined ? every : shown(own);
  const none = groups.length === 0 && (every.groups.length > 0 || every.more);
  return card(
    view,
    tier === null ? kind : t("entity.leader.trait_level", { kind, level: String(tier) }),
    groups,
    more
      ? t("entity.leader.trait_unlisted")
      : none
        ? t("entity.leader.trait_other_empires")
        : undefined,
  );
}
