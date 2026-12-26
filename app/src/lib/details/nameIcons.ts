/** The icons right of a name: a system's on the galaxy map, one body's in the system view. */
import type { ArchaeologySite } from "../../generated/ArchaeologySite";
import type { FleetSummary } from "../../generated/FleetSummary";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { MegastructureView } from "../../generated/MegastructureView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { ShipSizeView } from "../../generated/ShipSizeView";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { Names } from "../names";
import { t } from "../i18n";
import { FLEET_KINDS, fleetGlyph, fleetIconKeys, guardians } from "./fleets";
import { type Icon, preFtlIcon } from "./icons";
import { anomalyIcon, anomalyName, megastructureIcon, siteIcon } from "./labels";
import { shownMegastructures } from "../megastructures/megastructureLabels";

/** What the icons right of a name stand for. */
export interface NameIconSubject {
  /** The bodies they speak for, whose pre-FTL worlds get an icon and which the tooltips name. */
  readonly planets: readonly PlanetSummary[];
  /** Those with an icon of their own: a bypass has one in `bypasses`. */
  readonly megastructures: readonly MegastructureSummary[];
  readonly bypasses: readonly Icon[];
  readonly sites: readonly ArchaeologySite[];
  /** The name of the anomaly a body holds; the galaxy's row shows none. */
  readonly anomaly: string | null;
  /** The guardians in a system, with the icon of the first; null for none, and for a body. */
  readonly guardians: GuardianIcon | null;
}

/** The icon that stands for a system's guardians. */
export interface GuardianIcon {
  readonly icon: Icon;
  readonly fleets: readonly FleetSummary[];
}

export type NameIconKind =
  "guardians" | "megastructures" | "bypass" | "sites" | "anomaly" | "preFtl";

/** One icon right of a name, standing for every item of its kind. */
export interface NameIconSlot {
  readonly kind: NameIconKind;
  readonly icon: Icon;
  readonly count: number;
}

const NONE: readonly never[] = Object.freeze([]);

/** The pre-FTL worlds among the subject's bodies. */
export function preFtlWorlds(s: NameIconSubject): PlanetSummary[] {
  return s.planets.filter((p) => p.pre_ftl);
}

/**
 * The icons right of a name, in order: the guardians and the megastructures as one each, each
 * bypass, the dig sites as one, the anomaly and the pre-FTL civilisation.
 */
export function nameIconSlots(s: NameIconSubject, names: Names): NameIconSlot[] {
  const slots: NameIconSlot[] = [];
  if (s.guardians !== null) {
    const { icon, fleets } = s.guardians;
    slots.push({ kind: "guardians", icon, count: fleets.length });
  }
  const megastructures = megastructureIcon(s.megastructures, names);
  if (megastructures) {
    slots.push({ kind: "megastructures", icon: megastructures, count: s.megastructures.length });
  }
  for (const icon of s.bypasses) slots.push({ kind: "bypass", icon, count: 1 });
  const sites = siteIcon(
    s.sites.map((site) => site.kind),
    names,
  );
  if (sites) slots.push({ kind: "sites", icon: sites, count: s.sites.length });
  if (s.anomaly !== null) slots.push({ kind: "anomaly", icon: anomalyIcon(s.anomaly), count: 1 });
  if (preFtlWorlds(s).length > 0) slots.push({ kind: "preFtl", icon: preFtlIcon(), count: 1 });
  return slots;
}

/** Whether both draw the same icons, each with the same title and count. */
export function sameSlots(a: readonly NameIconSlot[], b: readonly NameIconSlot[]): boolean {
  return (
    a.length === b.length &&
    a.every(
      (x, i) => x.kind === b[i].kind && x.count === b[i].count && x.icon.label === b[i].icon.label,
    )
  );
}

function guardianIcon(d: SystemDetails, shipSizes: ShipSizes): GuardianIcon | null {
  const fleets = guardians(d);
  if (fleets.length === 0) return null;
  const icon: Icon = {
    keys: fleetIconKeys(fleets[0], shipSizes),
    glyph: fleetGlyph(fleets[0], shipSizes),
    label: t(FLEET_KINDS.guardian),
    frame: "poi",
  };
  return { icon, fleets };
}

type ShipSizes = ReadonlyMap<string, ShipSizeView>;
type MegastructureTypes = ReadonlyMap<string, MegastructureView>;
const NO_SHIP_SIZES: ShipSizes = new Map();
/**
 * A body draws no bypass icons, so only a gateway, an L-Gate and a hyper relay, which go by their
 * keys, are left out of its structures: a catapult has no other mark there.
 */
const BY_KEY: MegastructureTypes = new Map();

/** A system's icons, from its details and the bypasses touching it. */
export function systemIcons(
  d: SystemDetails,
  types: MegastructureTypes,
  bypasses: readonly Icon[] = NONE,
  shipSizes = NO_SHIP_SIZES,
): NameIconSubject {
  return {
    planets: d.planets,
    megastructures: shownMegastructures(d.megastructures, types),
    bypasses,
    sites: d.sites,
    anomaly: null,
    guardians: guardianIcon(d, shipSizes),
  };
}

/** One body's icons: the megastructures orbiting it and the dig sites on it, and its anomaly. */
export function bodyIcons(
  p: PlanetSummary,
  d: Pick<SystemDetails, "megastructures" | "sites">,
  names: Names,
): NameIconSubject {
  return {
    planets: [p],
    megastructures: shownMegastructures(
      d.megastructures.filter((m) => m.planet === p.id),
      BY_KEY,
    ),
    bypasses: NONE,
    sites: d.sites.filter((site) => site.planet === p.id),
    anomaly: p.anomaly ? anomalyName(p.anomaly, names) : null,
    guardians: null,
  };
}
