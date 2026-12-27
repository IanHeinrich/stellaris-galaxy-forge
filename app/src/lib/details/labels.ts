/** The English a system's planet, bypass and site keys read as. */
import type { BypassKind } from "../../generated/BypassKind";
import type { BypassLink } from "../../generated/BypassLink";
import type { Bounds } from "../../generated/Bounds";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { WormholeSummary } from "../../generated/WormholeSummary";
import type { MapTooltipText } from "../../store/mapChromeStore";
import { isAwaited, templateKeys, templateName, type Names } from "../names";
import { canonicalResource } from "../resources";
import type { GivenName } from "./spawnNames";
import { wholeTurn } from "./orbits";
import { capitalised, keyWords, titleCase } from "../text";
import { t, type MessageKey } from "../i18n";
import {
  ANOMALY_ICON_KEY,
  ARCHAEOLOGY_ICON_KEYS,
  MEGASTRUCTURE_ICON_KEY,
  PLANET_SIZE_ICON_KEY,
  bypassIconKey,
  type BypassKinds,
  type Icon,
} from "./icons";
import { megastructureName } from "../megastructures/megastructureLabels";
import { waystationType } from "./starbaseLabels";

export const FALLBACK_HABITABLE =
  /^pc_(continental|ocean|tropical|arid|desert|savannah|alpine|arctic|tundra|gaia|nuked|relic|city|habitat|ringworld_habitable|shattered_ring_habitable)$/;

export interface TooltipRow {
  label: MapTooltipText;
  value: MapTooltipText;
  stacked?: boolean;
}

/** Whether a planet is a colony: settled by an owner that is not a pre-FTL civilisation. */
export function isColony(p: Pick<PlanetSummary, "colonised" | "pre_ftl">): boolean {
  return p.colonised && !p.pre_ftl;
}

/** A range as a label reads it, rounded: one number, or its two ends. */
export function boundsText(bounds: Bounds): string {
  const min = Math.round(bounds.min);
  const max = Math.round(bounds.max);
  return min === max ? `${min}` : t("details.bounds.range", { min: String(min), max: String(max) });
}

/** A step out as a label reads it, with a plus where it steps outwards. */
export function stepText(step: Bounds): string {
  const text = boundsText(step);
  return Math.round(step.min) >= 0 ? `+${text}` : text;
}

/** A turn as a label reads it: "+90–270°", or "any angle" for a turn or more. */
export function turnText(step: Bounds): string {
  return wholeTurn(step) ? t("details.turn.any_angle") : `${stepText(step)}°`;
}

/** `Alpha Centauri III` → `Continental World · size 16 · capital · colonised by Earth`. */
export function planetLine(
  p: PlanetSummary,
  name: string,
  classLabel: string,
  ownerName: (id: number) => string,
  sizeIcon = false,
  classIcon: string | null = null,
): TooltipRow {
  const pieces: Array<string | { icon: string }> = [classLabel];
  if (p.size !== null) {
    if (sizeIcon) pieces.push(" ", { icon: PLANET_SIZE_ICON_KEY }, ` ${p.size}`);
    else pieces.push(` · ${t("details.planet_line.size", { size: String(p.size) })}`);
  }
  if (p.pre_ftl) pieces.push(` · ${t("details.planet_line.pre_ftl")}`);
  else if (p.capital) pieces.push(` · ${t("details.planet_line.capital")}`);
  if (isColony(p) && p.owner !== null) {
    pieces.push(` · ${t("details.planet_line.colonised_by", { owner: ownerName(p.owner) })}`);
  }
  const value = pieces.every((piece) => typeof piece === "string") ? pieces.join("") : pieces;
  const label: MapTooltipText = classIcon ? [{ icon: classIcon }, ` ${name}`] : name;
  return { label, value, stacked: true };
}

/** `pc_tropical` → `Tropical World`, `pc_gas_giant` → `Gas Giant`. */
export function planetClassLabel(planetClass: string): string {
  const words = planetClass
    .replace(/^pc_/, "")
    .replace(/_habitable$/, "")
    .split("_")
    .filter(Boolean);
  if (words.length === 0) return planetClass;
  const label = titleCase(words);
  const named = words.some((w) => /^(world|habitat|ringworld)$/.test(w));
  return FALLBACK_HABITABLE.test(planetClass) && !named
    ? t("details.class.fallback_world", { name: label })
    : label;
}

/** A body block without a class leaves the choice to the game, like `random`. */
const RANDOM_CLASSES: Record<string, MessageKey> = {
  "": "details.random_class.unset",
  none: "details.random_class.none",
  random: "details.random_class.random",
  random_colonizable: "details.random_class.random_colonizable",
  random_non_colonizable: "details.random_class.random_non_colonizable",
  random_asteroid: "details.random_class.random_asteroid",
  random_non_machine: "details.random_class.random_non_machine",
  random_non_ideal: "details.random_class.random_non_ideal",
  random_ruler: "details.random_class.random_ruler",
  random_pre_ftl: "details.random_class.random_pre_ftl",
};

/** `rl_habitable_planets` → `random from habitable planets`. */
export function randomListLabel(key: string): string {
  return t("details.random_class.list", { list: key.slice(3).replace(/_/g, " ") });
}

/** A belt kind as a readout names it: `rocky_asteroid_belt` is "rocky". */
export function beltLabel(kind: string): string {
  return kind.replace(/_asteroid_belt$|_belt$/, "").replace(/_/g, " ");
}

/** What a body's class is called: a planet class, one of the random kinds, or a random list. */
export function initClassLabel(planetClass: string): string {
  const random = RANDOM_CLASSES[planetClass];
  if (random !== undefined) return t(random);
  if (planetClass.startsWith("rl_")) return randomListLabel(planetClass);
  if (planetClass.startsWith("random")) return planetClass.replace(/_/g, " ");
  return planetClassLabel(planetClass);
}

/** Whether a body's class is left to the game to roll: none written, or the bare `random`. */
export function isUnrolledClass(planetClass: string): boolean {
  return planetClass === "" || planetClass === "random";
}

/** What a body's class reads as: the game's name, else the random kinds' words or the key made readable. */
export function bodyClassName(planetClass: string, names: Names, moon = false): string {
  // The game localises the class key "random" to nothing, so an empty entry is a miss.
  const text = names.get(planetClass);
  if (text) return text;
  return isUnrolledClass(planetClass) && moon
    ? t("details.random_class.random_moon")
    : initClassLabel(planetClass);
}

/** A body's name: its own, else its class's, capitalised. Empty while its own is on its way. */
export function bodyName(
  planet: Pick<PlanetSummary, "name" | "name_key" | "class"> & { moon?: boolean },
  names: Names,
): string {
  const named = templateName(planet);
  if (named !== "" || isAwaited(planet.name)) return named;
  return capitalised(bodyClassName(planet.class, names, planet.moon));
}

/** A body's name as the system list shows it: the name the game gives a scenario body, where told. */
export function shownBodyName(
  planet: PlanetSummary,
  given: ReadonlyMap<number, GivenName>,
  names: Names,
): string {
  return givenBodyName(planet, given.get(planet.id), names);
}

/** A body's name as `shownBodyName` gives it, from the one name the game gives it, if any. */
export function givenBodyName(
  planet: PlanetSummary,
  given: GivenName | undefined,
  names: Names,
): string {
  return given?.text ?? bodyName(planet, names);
}

/** One icon for all of `megastructures`, titled by the one or their count; null without any. */
export function megastructureIcon(
  megastructures: readonly MegastructureSummary[],
  names: Names,
): Icon | null {
  return collapsedIcon(
    megastructures.map((m) => megastructureName(m.kind, names)),
    "counts.megastructure",
    [MEGASTRUCTURE_ICON_KEY],
    "◈",
  );
}

/** One icon for all the archaeological sites here; null without any. */
export function siteIcon(kinds: readonly string[], names: Names): Icon | null {
  return collapsedIcon(
    kinds.map((kind) => siteName(kind, names)),
    "details.icon.archaeological_sites",
    ARCHAEOLOGY_ICON_KEYS,
    "⚱",
  );
}

function collapsedIcon(
  labels: string[],
  count: MessageKey,
  keys: string[],
  glyph: string,
): Icon | null {
  if (labels.length === 0) return null;
  const label = labels.length === 1 ? labels[0] : t(count, { n: labels.length });
  return { keys, glyph, label, frame: "poi" };
}

/** The bypasses the game names itself; `common/bypass` carries no display name for the rest. */
const BYPASS_NAMES: Record<string, MessageKey> = {
  wormhole: "details.bypass.wormhole",
  gateway: "details.bypass.gateway",
  l_gate: "details.bypass.l_gate",
  lgate: "details.bypass.l_gate",
};

/** What a bypass kind is called: the game's own word, else its key's words. */
export function bypassName(kind: string): string {
  const named = BYPASS_NAMES[kind];
  return named === undefined ? keyWords(kind) || kind : t(named);
}

/** The title of the link to a bypass's page, by the kinds `bypassName` names. */
const BYPASS_PAGES: Record<string, MessageKey> = {
  wormhole: "details.bypass.page_wormhole",
  gateway: "details.bypass.page_gateway",
  l_gate: "details.bypass.page_l_gate",
  lgate: "details.bypass.page_l_gate",
};

/** The title of the link to a bypass's page: "Open the gateway's page". */
export function bypassPageTitle(kind: string): string {
  const page = BYPASS_PAGES[kind];
  if (page !== undefined) return t(page);
  return t("details.bypass.page", { name: (keyWords(kind) || kind).toLowerCase() });
}

/** What the system view calls a wormhole: "Wormhole to Sol", or its kind alone with no partner. */
export function wormholeLabel(kind: string, partner: string | null): string {
  return partner === null
    ? bypassName(kind)
    : t("details.bypass.wormhole_to", { kind: bypassName(kind), partner });
}

/** A wormhole's name plate in the system view: "Hraztan Wormhole", or its kind alone with no system name. */
export function wormholePlateName(system: string, kind: string): string {
  return system === ""
    ? bypassName(kind)
    : t("details.bypass.plate", { system, kind: bypassName(kind) });
}

function bypassIcon(kind: string, label: string, kinds?: BypassKinds): Icon {
  const key = bypassIconKey(kind, kinds);
  return {
    keys: key === null ? [] : [key],
    glyph: "◎",
    label,
    frame: kind === "lgate" ? "lgate" : "bypass",
  };
}

/** The icon and label one of a scenario's bypass endpoints wears. */
export function scenarioBypassIcon(kind: BypassKind, kinds?: BypassKinds): Icon {
  switch (kind.type) {
    case "wormhole":
      return bypassIcon("wormhole", t("details.bypass.natural_wormhole"), kinds);
    case "gateway":
      return bypassIcon(
        "gateway",
        kind.ruined ? t("details.bypass.gateway_ruined") : bypassName("gateway"),
        kinds,
      );
    case "other":
      return bypassIcon(kind.kind, bypassName(kind.kind), kinds);
  }
}

/** Whether `link` is one of the system's `holes`, listed in its own right. */
function coveredBy(holes: readonly WormholeSummary[], link: BypassLink): boolean {
  if (link.type === "wormhole") return holes.some((hole) => hole.kind === "wormhole");
  return link.type === "other" && holes.some((hole) => hole.kind === link.kind);
}

/**
 * One icon per bypass touching system `id`, in the galaxy's order, but for the ones its
 * `holes` already list.
 */
export function bypassIcons(
  bypasses: readonly BypassLink[],
  id: number,
  kinds?: BypassKinds,
  holes: readonly WormholeSummary[] = [],
): Icon[] {
  const icons: Icon[] = [];
  for (const b of bypasses) {
    if (coveredBy(holes, b)) continue;
    switch (b.type) {
      case "wormhole":
        if (b.a === id || b.b === id) {
          icons.push(bypassIcon("wormhole", t("details.bypass.natural_wormhole"), kinds));
        }
        break;
      case "gateway":
        if (b.system === id) {
          const label = b.active ? bypassName("gateway") : t("details.bypass.gateway_inactive");
          icons.push(bypassIcon("gateway", label, kinds));
        }
        break;
      case "l_gate":
        if (b.system === id) icons.push(bypassIcon("lgate", bypassName("lgate"), kinds));
        break;
      case "other":
        if (b.system === id) icons.push(bypassIcon(b.kind, bypassName(b.kind), kinds));
        break;
    }
  }
  return icons;
}

/** `site_tiyanki_graveyard` → `Tiyanki Graveyard`. */
export function siteLabel(kind: string): string {
  const words = kind
    .replace(/^site_/, "")
    .split("_")
    .filter(Boolean);
  return words.length === 0 ? kind : titleCase(words);
}

/** What a dig site is called: the game's name, else its key's words. */
export function siteName(kind: string, names: Names): string {
  return names.get(kind) || siteLabel(kind);
}

/** What an anomaly category is called: the game's name, else its key's words. */
export function anomalyName(category: string, names: Names): string {
  return names.get(category) || keyWords(category.toLowerCase().replace(/_cat$/, ""));
}

/** The icon for the anomaly a planet holds, titled by its name. */
export function anomalyIcon(name: string): Icon {
  return { keys: [ANOMALY_ICON_KEY], glyph: "?", label: name, frame: "poi" };
}

/**
 * Every localisation key the map, the system view and the inspector show for `d`: planet, fleet
 * and station names, planet classes, anomaly categories, ship sizes, megastructure types, dig sites
 * and resource ids. The names of starbase levels come with the game data.
 */
export function detailNameKeys(d: SystemDetails): string[] {
  const keys: string[] = [];
  for (const p of d.planets) {
    keys.push(...templateKeys(p.name));
    keys.push(p.class);
    if (p.spawn?.changed_class) keys.push(p.spawn.changed_class);
    if (p.anomaly) keys.push(p.anomaly);
  }
  for (const f of d.fleets_present) {
    keys.push(...templateKeys(f.name));
    for (const s of f.ship_sizes) keys.push(s.key);
  }
  if (d.starbase) {
    keys.push(...templateKeys(d.starbase.name));
    if (waystationType(d.starbase.kind) !== null) keys.push(d.starbase.kind);
  }
  for (const s of d.other_starbases) keys.push(...templateKeys(s.name));
  for (const m of d.megastructures) keys.push(m.kind);
  for (const s of d.sites) keys.push(s.kind);
  if (d.spawn) keys.push(...d.spawn.sites);
  for (const r of d.resources) keys.push(canonicalResource(r.resource));
  return keys.filter((key) => key !== "");
}
