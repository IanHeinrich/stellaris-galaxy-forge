import type { LeaderTraitView } from "../../../generated/LeaderTraitView";
import { t } from "../../../lib/i18n";
import { TRAIT_KINDS } from "../../../lib/leaderTraits";
import type { CardItem } from "../HoverCard";

/** What a trait's card says on the leader's page and in the picker. */
export function traitCard(view: LeaderTraitView): CardItem {
  return {
    label: view.name,
    effects: [],
    category: t(TRAIT_KINDS[view.kind]),
    description: view.description ?? undefined,
  };
}
