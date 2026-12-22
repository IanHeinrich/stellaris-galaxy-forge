import type { BypassLink } from "../../generated/BypassLink";
import type { DepositCount } from "../../generated/DepositCount";
import type { FleetSummary } from "../../generated/FleetSummary";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { FALLBACK_HABITABLE, isColony } from "../../lib/details/labels";
import { t, type MessageKey } from "../../lib/i18n";
import { keyWords } from "../../lib/text";

export { fleetGlyph, fleetIcon, fleetIconKeys } from "../../lib/details/fleets";

export const POP_ICON_KEY = "sprite:GFX_pop";

/** Deposits beyond this many move to a line of their own under the detail line. */
export const INLINE_RESOURCES = 3;

/** Rows past this many are hidden behind "show N more". */
export const LIST_LIMIT = 8;

/** `5432` → `5.4K`, `12` → `12`: pop counts as the game writes them. */
export function formatPops(n: number): string {
  if (n < 1000) return String(Math.round(n));
  if (n < 1_000_000) return `${trim(n / 1000)}K`;
  return `${trim(n / 1_000_000)}M`;
}

function trim(n: number): string {
  return String(Math.round(n * 10) / 10);
}

export function habitable(p: PlanetSummary): boolean {
  return p.habitable ?? FALLBACK_HABITABLE.test(p.class);
}

function planetRank(p: PlanetSummary, isStar: (p: PlanetSummary) => boolean): number {
  if (isStar(p)) return 0;
  if (p.capital) return 1;
  if (p.colonised) return 2;
  return habitable(p) ? 3 : 4;
}

/**
 * The star first, then the capital, the colonies, the free habitable worlds and the rest. A moon
 * has no parent field in the save, so it belongs to the planet it follows in file order and
 * travels with it.
 */
export function orderedPlanets(
  planets: readonly PlanetSummary[],
  isStar: (p: PlanetSummary) => boolean,
): PlanetSummary[] {
  const groups: PlanetSummary[][] = [];
  for (const p of planets) {
    if (!p.moon || groups.length === 0) groups.push([p]);
    else groups[groups.length - 1].push(p);
  }
  return groups
    .map((planets, index) => ({ planets, index, rank: planetRank(planets[0], isStar) }))
    .sort((a, b) => a.rank - b.rank || a.index - b.index)
    .flatMap((g) => g.planets);
}

export interface PlanetTotals {
  colonies: number;
  preFtl: number;
  pops: number;
}

export function planetTotals(planets: readonly PlanetSummary[]): PlanetTotals {
  return {
    colonies: planets.filter(isColony).length,
    preFtl: planets.filter((p) => p.pre_ftl).length,
    pops: planets.reduce((total, p) => total + p.pops, 0),
  };
}

/** Whether the save's bypass list has this system's gateway open. */
export function gatewayActive(bypasses: readonly BypassLink[], system: number): boolean {
  return bypasses.some((b) => b.type === "gateway" && b.system === system && b.active);
}

const SHIP_ROLES = new Map<string, MessageKey>([
  ["constructor", "inspector.rows.role_constructor"],
  ["science", "inspector.rows.role_science"],
  ["colonizer", "inspector.rows.role_colonizer"],
  ["transport", "inspector.rows.role_transport"],
]);

/** The save's own deposit keys with their counts, as the resource pills' title lists them. */
export function depositTitle(deposits: readonly DepositCount[]): string | undefined {
  if (deposits.length === 0) return undefined;
  return deposits.map((d) => (d.count > 1 ? `${d.key} ×${d.count}` : d.key)).join(" · ");
}

/** What a utility fleet is: its first ship size, localised when the game data knows the key. */
export function shipRole(f: FleetSummary, names: ReadonlyMap<string, string>): string {
  const key = f.ship_sizes[0]?.key;
  if (!key) return t("inspector.rows.no_ships");
  const role = SHIP_ROLES.get(key);
  return names.get(key) ?? (role === undefined ? keyWords(key) : t(role));
}

export function shipSizeChips(f: FleetSummary, names: ReadonlyMap<string, string>): string {
  return f.ship_sizes
    .map(({ key, count }) =>
      t("inspector.rows.ship_size_chip", {
        count: String(count),
        name: names.get(key) ?? keyWords(key),
      }),
    )
    .join(" · ");
}
