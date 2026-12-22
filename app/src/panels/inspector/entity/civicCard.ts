import type { CivicView } from "../../../generated/CivicView";
import { t } from "../../../lib/i18n";
import type { CardItem } from "../HoverCard";

/** What a civic's card shows: what it does, and what of that happens only when a game starts. */
export function civicCard(def: CivicView): CardItem {
  return {
    label: def.name,
    category: def.source ?? undefined,
    effects: def.effects,
    note: def.start_effects ? t("entity.civics.start_effects") : undefined,
    description: def.description,
  };
}
