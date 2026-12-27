import type { CountRange } from "../../generated/CountRange";
import type { DepositView } from "../../generated/DepositView";
import type { InitPlanetView } from "../../generated/InitPlanetView";
import type { InitializerView } from "../../generated/InitializerView";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import { initClassLabel, randomListLabel } from "../details/labels";
import { STAR_BODY_CLASS } from "../details/starBody";
import { resourceRows, type ResourceRow } from "../resources";

/** One body an initializer spawns, ready to render. */
export interface InitializerRow {
  id: string;
  moon: boolean;
  /** The class as the initializer writes it, which also decides the icon's tint. */
  planetClass: string;
  /** The localisation key of that class, or null for the random kinds the game names none of. */
  classKey: string | null;
  classLabel: string;
  sprite: string | null;
  /** The localisation key of the body's own name; null when the initializer leaves it to the game. */
  nameKey: string | null;
  size: string | null;
  /** How many the game places. */
  count: CountRange;
  homePlanet: boolean;
  /** `null` when the game rolls the ring. */
  ring: boolean | null;
  resources: ResourceRow[];
}

/** The star the system is built around: the localised class, the list a random one draws from, or the key. */
export function starClassLabel(
  starClass: string | null,
  names: ReadonlyMap<string, string> = new Map(),
): string {
  if (starClass === null || starClass === "") return "random";
  if (starClass.startsWith("rl_")) return randomListLabel(starClass);
  return names.get(starClass) ?? starClass;
}

/** `16`, or `10–20` for a size the game rolls between two bounds. */
function sizeText(size: [number, number] | null): string | null {
  if (size === null) return null;
  const [min, max] = size;
  return min === max ? String(min) : `${min}–${max}`;
}

/** What the named deposits produce, summed per resource in the game's display order. */
function depositRows(
  keys: readonly string[],
  deposits: ReadonlyMap<string, DepositView>,
  icons: ReadonlyMap<string, string>,
): ResourceRow[] {
  const totals = new Map<string, number>();
  for (const key of keys) {
    for (const [resource, amount] of deposits.get(key)?.produces ?? []) {
      totals.set(resource, (totals.get(resource) ?? 0) + amount);
    }
  }
  return resourceRows(totals, icons);
}

/** The localisation key of a body's class, or null for the random kinds the game names none of. */
function classKeyOf(planet: InitPlanetView): string | null {
  return planet.class.startsWith("pc_") ? planet.class : null;
}

function bodyRow(
  planet: InitPlanetView,
  id: string,
  moon: boolean,
  classes: ReadonlyMap<string, PlanetClassView>,
  deposits: ReadonlyMap<string, DepositView>,
  icons: ReadonlyMap<string, string>,
): InitializerRow {
  return {
    id,
    moon,
    planetClass: planet.class,
    classKey: classKeyOf(planet),
    classLabel: initClassLabel(planet.class),
    sprite: classes.get(planet.class)?.icon_sprite ?? null,
    nameKey: planet.name,
    size: sizeText(planet.size),
    count: planet.count,
    homePlanet: planet.home_planet,
    ring: planet.has_ring,
    resources: depositRows(planet.deposits, deposits, icons),
  };
}

/**
 * Every planet and moon the initializer spawns, flattened in file order with each moon after its
 * planet. A star is left out, as the Star row already says what the system's are, and what orbits
 * one is a planet.
 */
export function initializerRows(
  view: InitializerView,
  classes: ReadonlyMap<string, PlanetClassView>,
  deposits: ReadonlyMap<string, DepositView>,
  icons: ReadonlyMap<string, string> = new Map(),
): InitializerRow[] {
  const rowsOf = (body: InitPlanetView, id: string, moon: boolean): InitializerRow[] => {
    const star = body.class === STAR_BODY_CLASS || classes.get(body.class)?.star === true;
    return [
      ...(star ? [] : [bodyRow(body, id, moon, classes, deposits, icons)]),
      ...body.moons.flatMap((orbiting, i) => rowsOf(orbiting, `${id}.${i}`, !star)),
    ];
  };
  return view.planets.flatMap((planet, i) => rowsOf(planet, String(i), false));
}

/** Every localisation key shown of `view`: its star, its bodies' classes and names and its countries. */
export function initializerNameKeys(view: InitializerView): string[] {
  const ofBodies = (bodies: readonly InitPlanetView[]): (string | null)[] =>
    bodies.flatMap((body) => [classKeyOf(body), body.name, ...ofBodies(body.moons)]);
  return [view.class, ...ofBodies(view.planets), ...view.countries.map((c) => c.name_key)].filter(
    (key) => key !== null,
  );
}
