import type { LeaderTraitView } from "../../../generated/LeaderTraitView";
import type { TraitEffectsView } from "../../../generated/TraitEffectsView";
import { t } from "../../../lib/i18n";
import { TRAIT_CONDITIONS, TRAIT_KINDS } from "../../../lib/leaderTraits";
import type { CardItem } from "../HoverCard";

function effectsHeading({ heading, when }: TraitEffectsView): string | null {
  if (when === null) return heading;
  const words = t(TRAIT_CONDITIONS[when]);
  return heading === null
    ? words
    : t("entity.leader.trait_place_and_when", { place: heading, when: words });
}

/**
 * What a trait's card says on the leader's page and in the pickers, with what it does for a leader
 * of `leaderClass`, or for the first class that can have it where that one can't.
 */
export function traitCard(view: LeaderTraitView, leaderClass: string): CardItem {
  const kind = t(TRAIT_KINDS[view.kind]);
  const { tier } = view;
  const shownClass = view.classes.includes(leaderClass) ? leaderClass : view.classes[0];
  return {
    label: view.name,
    sections: view.effects
      .filter(({ classes }) => classes.includes(shownClass))
      .map((group) => ({ heading: effectsHeading(group), lines: group.lines })),
    effects: [],
    category: tier === null ? kind : t("entity.leader.trait_level", { kind, level: String(tier) }),
    description: view.description ?? undefined,
  };
}
