import type { CivicView } from "../../../../generated/CivicView";
import type { CardItem } from "../../HoverCard";

/** What a civic's card shows: what it does, and its flavour text. */
export function civicCard(def: CivicView): CardItem {
  return {
    label: def.name,
    category: def.source ?? undefined,
    effects: def.effects,
    description: def.description,
  };
}
