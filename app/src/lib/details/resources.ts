/** What a system's deposits yield, as the details row, its chips and the inspector show it. */
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { ResourceAmount } from "../../generated/ResourceAmount";
import type { SystemDetails } from "../../generated/SystemDetails";
import { canonicalResource, resourceRows as rowsInOrder, type ResourceRow } from "../resources";
import type { Names } from "../names";
import { t, type MessageKey } from "../i18n";
import { titleCase } from "../text";

const ABBREVIATIONS: Readonly<Record<string, MessageKey>> = {
  physics_research: "details.resource_abbrev.physics",
  society_research: "details.resource_abbrev.society",
  engineering_research: "details.resource_abbrev.engineering",
};

export type { ResourceRow };

function summed(
  amounts: readonly ResourceAmount[],
  icons: ReadonlyMap<string, string>,
): ResourceRow[] {
  const totals = new Map<string, number>();
  for (const { resource, amount } of amounts) {
    const key = canonicalResource(resource);
    totals.set(key, (totals.get(key) ?? 0) + amount);
  }
  return rowsInOrder(totals, icons);
}

/** What the system's deposits yield per resource, the save's names mapped onto the game's. */
export function resourceRows(
  d: SystemDetails,
  icons: ReadonlyMap<string, string> = new Map(),
): ResourceRow[] {
  return summed(d.resources, icons);
}

/** What one body's deposits yield per resource, in the same order as a system's. */
export function planetResourceRows(
  planet: PlanetSummary,
  icons: ReadonlyMap<string, string> = new Map(),
): ResourceRow[] {
  return summed(planet.deposits, icons);
}

/** What a megastructure type `produces` each month, per resource, in the same order. */
export function producedRows(
  produces: readonly (readonly [string, number])[],
  icons: ReadonlyMap<string, string> = new Map(),
): ResourceRow[] {
  return summed(
    produces.map(([resource, amount]) => ({ resource, amount })),
    icons,
  );
}

/** Width of one resource cell for `count` resources: the game's row stays dense, to slight overlap. */
export function resourceStride(count: number): number {
  const t = Math.min(1, Math.max(0, (count - 3) / 5));
  return 17 - 5 * t;
}

export function formatAmount(n: number): string {
  return String(Math.round(n * 10) / 10);
}

/** The words of a resource's key, without the `sr_` or a mod's `more_sr_` it starts with. */
function wordsOf(resource: string): string[] {
  return resource
    .replace(/^([a-z]+_)?sr_/i, "")
    .split("_")
    .filter(Boolean);
}

/** `E`, `M`, `Eng`, `CG`: the chip shown for a resource when its icon is unavailable. */
export function resourceAbbrev(resource: string): string {
  const known = ABBREVIATIONS[resource];
  if (known) return t(known);
  const words = wordsOf(resource);
  if (words.length === 0) return "?";
  const letters =
    words.length === 1
      ? words[0][0]
      : words
          .slice(0, 3)
          .map((w) => w[0])
          .join("");
  return letters.toUpperCase();
}

/** `sr_dark_matter` → `Dark Matter`, the stand-in for a resource's localised name. */
export function resourceLabel(resource: string): string {
  const words = wordsOf(resource);
  return words.length === 0 ? resource : titleCase(words);
}

/** What a resource is called: the game's name, else its key's words. */
export function resourceName(resource: string, names: Names): string {
  return names.get(resource) || resourceLabel(resource);
}

export function resourceChips(d: SystemDetails): string {
  return resourceRows(d)
    .map((r) => `${resourceAbbrev(r.resource)} ${formatAmount(r.amount)}`)
    .join(" · ");
}
