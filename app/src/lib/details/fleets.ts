/** The fleets present: how they group by owner, their power and icon, and their owners' flags. */
import type { CountryNode } from "../../generated/CountryNode";
import type { EntityView } from "../../generated/EntityView";
import type { Fact } from "../../generated/Fact";
import type { FleetSummary } from "../../generated/FleetSummary";
import type { ShipRole } from "../../generated/ShipRole";
import type { ShipSizeView } from "../../generated/ShipSizeView";
import type { SystemDetails } from "../../generated/SystemDetails";
import { type CountryTypes, isFauna } from "../empires/countryKinds";
import { flagKey } from "../empires/flagKey";
import { t, type MessageKey } from "../i18n";
import { canonicalResource, resourceSprite } from "../resources";
import { thousands } from "../text";
import { MINING_STATION_ICON_KEY, RESEARCH_STATION_ICON_KEY, starbaseTileKeys } from "./icons";
import { listing } from "./listing";

export interface FleetGroup {
  owner: number | null;
  name: string;
  power: number;
  fleets: FleetSummary[];
}

/** Every ship in the fleet is knocked out. */
export function fleetDisabled(f: FleetSummary): boolean {
  return f.military_power === 0 && f.ships > 0 && f.disabled_ships >= f.ships;
}

/** A fleet's power as the game shows it: a skull for a planet killer, "disabled" when every ship is out. */
export function fleetPower(f: FleetSummary): string {
  if (f.planet_killer) return "☠";
  if (fleetDisabled(f)) return t("details.fleets.disabled");
  return formatPower(f.military_power);
}

/** The power of `fleets` together, those out of action left out; null where none has any. */
export function fleetsPower(fleets: readonly FleetSummary[]): string | null {
  const fit = fleets.filter((f) => f.military && !fleetDisabled(f));
  const power = fit.reduce((sum, f) => sum + f.military_power, 0);
  return power > 0 ? formatPower(power) : null;
}

/** Whether a fleet's power reads as a number, and not as the skull or "disabled", which stand on their own. */
export function powerCounts(f: FleetSummary): boolean {
  return f.military && !f.planet_killer && !fleetDisabled(f);
}

/** The game's own mark for military power. */
export const POWER_ICON = "sprite:GFX_text_military_power";

/** `power` in a tooltip, after the game's mark for it. */
export function markedPower(power: string): (string | { icon: string })[] {
  return [{ icon: POWER_ICON }, ` ${power}`];
}

/** A fleet's power in a tooltip: the game's mark and the number, or the skull or "disabled" alone. */
export function shownPower(f: FleetSummary): string | (string | { icon: string })[] {
  return powerCounts(f) ? markedPower(fleetPower(f)) : fleetPower(f);
}

/** `8,019` below a million, `1.01m` from there. */
export function formatPower(n: number): string {
  if (n < 1_000_000) return thousands(Math.round(n));
  return `${(n / 1_000_000).toFixed(2)}m`;
}

export function fleetLabel(count: number): string {
  return t("counts.fleet", { n: count });
}

export function militaryFleets(d: SystemDetails): FleetSummary[] {
  return d.fleets_present.filter((f) => f.military);
}

/**
 * The military fleets present grouped by owner in order of first appearance, ownerless ones
 * last as the neutral group, each with its summed power.
 */
export function fleetGroups(d: SystemDetails, countryName: (id: number) => string): FleetGroup[] {
  const groups = new Map<number | null, FleetGroup>();
  for (const f of militaryFleets(d)) {
    let g = groups.get(f.owner);
    if (!g) {
      g = {
        owner: f.owner,
        name: f.owner === null ? t("details.fleets.neutral") : countryName(f.owner),
        power: 0,
        fleets: [],
      };
      groups.set(f.owner, g);
    }
    g.power += f.military_power;
    g.fleets.push(f);
  }
  return [...groups.values()].sort((a, b) => Number(a.owner === null) - Number(b.owner === null));
}

/** The empire and fauna sides of the fleets present, each empty when nobody of that kind is here. */
export function fleetSides(
  groups: readonly FleetGroup[],
  countries: ReadonlyMap<number, CountryNode>,
  types: CountryTypes,
): { empire: FleetGroup[]; fauna: FleetGroup[] } {
  const empire: FleetGroup[] = [];
  const fauna: FleetGroup[] = [];
  for (const g of groups) {
    const country = g.owner === null ? undefined : countries.get(g.owner);
    (isFauna(country, types) ? fauna : empire).push(g);
  }
  return { empire, fauna };
}

/** Whether `f` stands in its system on its own: it is no station, or it is a guardian. */
export function standsAlone(f: FleetSummary): boolean {
  return f.station !== true || f.boss === true;
}

/** The system whose cached details list fleet `id` as one that stands alone, or null while none do. */
export function systemOfFleet(
  details: ReadonlyMap<number, SystemDetails>,
  id: number,
): number | null {
  const found = listing(details, "fleets_present", id);
  return found !== null && standsAlone(found.entry) ? found.system : null;
}

/** The path of a fleet's `System` fact among its Overview facts, joined with `/`. */
export const FLEET_SYSTEM_FACT = "movement_manager/coordinate/origin";

/**
 * Where the core says the fleet `view` reads is: the fact's link is its system, or null in
 * hyperspace. Undefined for a station but a guardian that is one.
 */
export function fleetPlace(view: Pick<EntityView, "overview">): Fact | undefined {
  return view.overview.find((f) => f.path?.join("/") === FLEET_SYSTEM_FACT);
}

/** What a guardian and a monster are called, on their pages and wherever one is named. */
export const FLEET_KINDS = {
  guardian: "details.fleets.guardian",
  monster: "details.fleets.monster",
} as const satisfies Record<string, MessageKey>;

/**
 * What `f` is besides somebody's fleet: a guardian, or a monster, which a country of space
 * creatures owns. Null for any other, and for one whose owner is unknown.
 */
export function fleetKind(
  f: FleetSummary,
  countries: ReadonlyMap<number, CountryNode>,
  types: CountryTypes,
): keyof typeof FLEET_KINDS | null {
  if (f.boss === true) return "guardian";
  const country = f.owner === null ? undefined : countries.get(f.owner);
  return country !== undefined && isFauna(country, types) ? "monster" : null;
}

export function guardians(d: SystemDetails): FleetSummary[] {
  return d.fleets_present.filter((f) => f.boss === true);
}

const MILITARY_RANK = /^ship_size_military_(\d+)$/;

/**
 * The badge a fleet wears: the icon of the highest military rank among its ships, else the icon
 * of its first ship size.
 */
export function fleetIcon(
  f: FleetSummary,
  shipSizes: ReadonlyMap<string, ShipSizeView>,
): string | null {
  return badgeSize(f, shipSizes)?.icon ?? null;
}

/** The ship size whose icon is the fleet's badge. */
function badgeSize(
  f: FleetSummary,
  shipSizes: ReadonlyMap<string, ShipSizeView>,
): ShipSizeView | null {
  let best: ShipSizeView | null = null;
  let bestRank = 0;
  let first: ShipSizeView | null = null;
  for (const { key } of f.ship_sizes) {
    const size = shipSizes.get(key);
    if (!size?.icon) continue;
    first ??= size;
    const rank = MILITARY_RANK.exec(size.icon);
    if (rank && Number(rank[1]) > bestRank) {
      bestRank = Number(rank[1]);
      best = size;
    }
  }
  return best ?? first;
}

/** The game's pictures of a station of `size`, in order; none for a hull that is no station. */
function stationIcons(size: ShipSizeView | undefined): string[] {
  if (size === undefined) return [];
  if (size.role === "mining_station") return [MINING_STATION_ICON_KEY];
  if (size.role === "research_station") return [RESEARCH_STATION_ICON_KEY];
  if (size.role !== "starbase" || size.icon_frame === null) return [];
  return [...starbaseTileKeys(size.icon_frame), ...(size.icon ? [`sprite:GFX_${size.icon}`] : [])];
}

/**
 * The texture keys a fleet row draws: the first resource a station works, then the station's own
 * picture, else its ship-size icon.
 */
export function fleetIconKeys(
  f: FleetSummary,
  shipSizes: ReadonlyMap<string, ShipSizeView>,
  resourceIcons: ReadonlyMap<string, string> = new Map(),
): string[] {
  const station = stationIcons(shipSizes.get(f.ship_sizes[0]?.key ?? ""));
  if (station.length > 0) {
    const worked = f.works[0];
    if (worked === undefined) return station;
    return [resourceSprite(canonicalResource(worked), resourceIcons), ...station];
  }
  const icon = fleetIcon(f, shipSizes);
  return icon ? [`sprite:GFX_${icon}`] : [];
}

const ROLE_GLYPHS: Readonly<Partial<Record<ShipRole, string>>> = {
  military: "⋀",
  constructor: "🔧",
  science: "⚛",
  colonizer: "⌂",
};

/** The glyph drawn when the ship-size sprite is unavailable. */
export function fleetGlyph(f: FleetSummary, shipSizes: ReadonlyMap<string, ShipSizeView>): string {
  const role = badgeSize(f, shipSizes)?.role ?? null;
  return (role !== null && ROLE_GLYPHS[role]) || "✶";
}

export function empireFlagKey(country: CountryNode | undefined): string | null {
  const icon = country?.flag_icon;
  const background = country?.flag_background;
  if (!icon || !background) return null;
  return flagKey(background, icon, country.colors);
}
