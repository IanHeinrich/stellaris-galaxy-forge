import type { ShipPartSort } from "../../generated/ShipPartSort";
import { WIKI_URL } from "../../generated/shell";

/** The wiki's page on each sort of ship part. */
const PAGES: Record<ShipPartSort, string> = {
  weapon: "Weapon_components",
  utility: "Utility_components",
  core: "Core_components",
};

/**
 * The Stellaris wiki's page with the ship part called `name`. The browser scrolls to the name where
 * the page has it, and opens the page at its top where it doesn't.
 */
export function wikiPage(part: ShipPartSort, name: string): string {
  // A hyphen means something of its own in a text fragment.
  const found = encodeURIComponent(name).replace(/-/g, "%2D");
  return `${WIKI_URL}${PAGES[part]}#:~:text=${found}`;
}
