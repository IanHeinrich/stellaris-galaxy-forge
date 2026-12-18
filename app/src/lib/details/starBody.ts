/** What one star body of a save system can become, and whether its system's class still fits. */
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { StarClassView } from "../../generated/StarClassView";
import type { SystemDetails } from "../../generated/SystemDetails";
import { t, type MessageKey } from "../i18n";
import type { GroupedRow } from "./picker";

export interface FoundPlanet {
  system: number;
  planet: PlanetSummary;
}

/** Planet `id` and the system it is in, from whichever system's read details list it. */
export function findPlanet(
  details: ReadonlyMap<number, SystemDetails>,
  id: number,
): FoundPlanet | null {
  for (const read of details.values()) {
    const planet = read.planets.find((p) => p.id === id);
    if (planet) return { system: read.id, planet };
  }
  return null;
}

/** The class an initializer writes for the body standing in for the system's own star. */
export const STAR_BODY_CLASS = "star";

/** The star bodies of the collapsed remnants: none of them is a star as the pickers group them. */
const EXOTIC_BODIES = new Set(["pc_black_hole", "pc_neutron_star", "pc_pulsar"]);

/** Whether a star body's class is an ordinary `*_star`, not one of the collapsed remnants. */
export function isOrdinaryStarBody(planetClass: string): boolean {
  return planetClass.endsWith("_star") && !EXOTIC_BODIES.has(planetClass);
}

/**
 * Star names joined by " + " in their order, a run of one name written once with its count:
 * "Class F Star ×3 + Class G Star". A name that comes back after another stays apart, since
 * the order is the order of the stars.
 */
export function joinStarNames(names: readonly string[]): string {
  const runs: [string, number][] = [];
  for (const name of names) {
    const last = runs[runs.length - 1];
    if (last !== undefined && last[0] === name) last[1] += 1;
    else runs.push([name, 1]);
  }
  return runs.map(([name, n]) => (n > 1 ? `${name} ×${n}` : name)).join(" + ");
}

/** The group a star body's class sits in on a picker. */
export function starGroup(planetClass: string): string {
  return t(isOrdinaryStarBody(planetClass) ? STAR_GROUP_STARS : STAR_GROUP_EXOTIC);
}

/** The picker's group names for a single star: an ordinary one, or an exotic body. */
export const STAR_GROUP_STARS: MessageKey = "details.star.group_stars";
export const STAR_GROUP_EXOTIC: MessageKey = "details.star.group_exotic";

/**
 * Whether a body is a star: the bare `star` an initializer writes, a planet class the game flags
 * `star` or a `star_classes` key, and by its key alone while no game data is loaded.
 */
export function isStarBody(
  planetClass: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  starClasses: ReadonlyMap<string, StarClassView>,
): boolean {
  if (planetClass === STAR_BODY_CLASS) return true;
  if (planetClasses.size === 0) {
    return planetClass.endsWith("_star") || EXOTIC_BODIES.has(planetClass);
  }
  return planetClasses.get(planetClass)?.star ?? starClasses.has(planetClass);
}

/** The game data that tells a star body from a planet. */
export interface StarFacts {
  planetClasses: ReadonlyMap<string, PlanetClassView>;
  starClasses: ReadonlyMap<string, StarClassView>;
}

/** Whether `body` is a star: one the core gives a star class, else one its class makes a star. */
export function isStar(
  body: Pick<PlanetSummary, "class" | "star_class">,
  facts: StarFacts,
): boolean {
  return (
    body.star_class !== undefined || isStarBody(body.class, facts.planetClasses, facts.starClasses)
  );
}

/** Whether two lists hold the same classes, in any order. */
export function sameBodies(a: readonly string[], b: readonly string[]): boolean {
  const sorted = (keys: readonly string[]) => [...keys].sort().join("|");
  return sorted(a) === sorted(b);
}

/** The planet classes a star body can become: every one the game flags `star`, not `current`. */
export function starTypeChoices(
  current: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): string[] {
  return [...planetClasses.values()].filter((c) => c.star && c.key !== current).map((c) => c.key);
}

/** The picker's rows: ordinary stars before the exotic bodies, each group sorted by name. */
export function starTypeRows(
  choices: readonly string[],
  label: (key: string) => string,
): GroupedRow[] {
  const exotic = (row: GroupedRow) => (isOrdinaryStarBody(row.key) ? 0 : 1);
  return choices
    .map((key) => ({ key, label: label(key), group: starGroup(key) }))
    .sort((a, b) => exotic(a) - exotic(b) || a.label.localeCompare(b.label));
}

/**
 * The star class each planet class makes on its own, by planet class: the one whose only body it
 * is, preferring a class a new galaxy rolls over a crisis or scripted variant.
 */
export function singleStarClasses(
  starClasses: ReadonlyMap<string, StarClassView>,
): Map<string, StarClassView> {
  const singles = new Map<string, StarClassView>();
  for (const view of starClasses.values()) {
    if (view.planet_keys.length !== 1) continue;
    const body = view.planet_keys[0];
    const held = singles.get(body);
    if (held === undefined || (held.spawn_odds === 0 && view.spawn_odds > 0)) {
      singles.set(body, view);
    }
  }
  return singles;
}

/**
 * The class whose stars are exactly `bodies`, in any order: `current` when it fits, else one a new
 * galaxy rolls, else any; `null` when no class has them.
 */
export function classForBodies(
  bodies: readonly string[],
  current: string,
  starClasses: ReadonlyMap<string, StarClassView>,
): string | null {
  const fits = [...starClasses.values()].filter((c) => sameBodies(c.planet_keys, bodies));
  const pick = fits.find((c) => c.key === current) ?? fits.find((c) => c.spawn_odds > 0) ?? fits[0];
  return pick?.key ?? null;
}

/**
 * The star bodies' classes when they are not the class's `planet_keys` in any order, or for a
 * class listing the stars a system may have, when one is none of them; `null` when they fit,
 * when there are none, or when the install does not know the class or lists no star for it.
 */
export function starMismatch(
  bodies: readonly string[],
  starClass: StarClassView | undefined,
): string[] | null {
  if (starClass === undefined || bodies.length === 0) return null;
  const keys = starClass.planet_keys;
  if (keys.length === 0) return null;
  const fits =
    starClass.alternatives === true
      ? bodies.every((body) => keys.includes(body))
      : sameBodies(bodies, keys);
  return fits ? null : [...bodies];
}

/**
 * A multiple star's bodies, one entry per star; none for a single star, an unknown class, or a
 * class whose list holds the stars a system of it may have.
 */
export function eachStarKeys(starClass: StarClassView | undefined): string[] {
  if (starClass === undefined || starClass.alternatives === true) return [];
  return starClass.planet_keys.length > 1 ? starClass.planet_keys : [];
}

/** How many stars a system of `starClass` has: one for a class listing the stars it may have. */
export function starCount(starClass: StarClassView): number {
  return Math.max(eachStarKeys(starClass).length, Math.min(starClass.planet_keys.length, 1));
}
