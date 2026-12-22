import type { LeaderTraitView } from "../../../generated/LeaderTraitView";
import { t } from "../../../lib/i18n";
import { TRAIT_KINDS } from "../../../lib/leaderTraits";
import type { CardItem } from "../HoverCard";

/** What a trait's card says on the leader's page and in the picker. */
export function traitCard(view: LeaderTraitView): CardItem {
  const kind = t(TRAIT_KINDS[view.kind]);
  const { tier } = view;
  return {
    label: view.name,
    effects: [],
    category: tier === null ? kind : t("entity.leader.trait_level", { kind, level: String(tier) }),
    description: view.description ?? undefined,
  };
}
