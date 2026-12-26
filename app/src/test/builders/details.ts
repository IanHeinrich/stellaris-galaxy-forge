import type { BeltKindView } from "../../generated/BeltKindView";
import type { BodyLayout } from "../../generated/BodyLayout";
import type { BodyRole } from "../../generated/BodyRole";
import type { FleetSummary } from "../../generated/FleetSummary";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { PlanetPageColony } from "../../generated/PlanetPageColony";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { ShipSizeView } from "../../generated/ShipSizeView";
import type { StarbaseLevelView } from "../../generated/StarbaseLevelView";
import type { StarbaseSummary } from "../../generated/StarbaseSummary";
import type { StarClassView } from "../../generated/StarClassView";
import type { SystemDetails } from "../../generated/SystemDetails";
import { isStarBody } from "../../lib/details/starBody";
import { name, detail } from "./common";

/** Empty details for one system; a test fills in what it asserts on. */
export function systemDetails(over: Partial<SystemDetails> = {}): SystemDetails {
  return {
    id: 1,
    resources: [],
    planets: [],
    starbase: null,
    other_starbases: [],
    fleets: { fleet_count: 0, military_count: 0, ship_count: 0, military_power: 0 },
    fleets_present: [],
    megastructures: [],
    sites: [],
    with_game_data: false,
    belts: [],
    inner_radius: null,
    wormholes: [],
    orbit_lines: [],
    ...over,
  };
}

/** The one `PlanetSummary` builder: an uncolonised world of unstated size. */
export function planetSummary(over: Partial<PlanetSummary> = {}): PlanetSummary {
  return {
    id: 1,
    class: "pc_continental",
    name: name("NAME_Planet"),
    name_key: "NAME_Planet",
    pre_ftl: false,
    size: null,
    orbit: null,
    deposits: [],
    deposit_keys: [],
    pops: 0,
    colonised: false,
    capital: false,
    habitable: null,
    owner: null,
    moon: false,
    role: over.moon ? "moon" : "planet",
    parent: null,
    layout: null,
    ring: null,
    own_line: true,
    kept_line: null,
    drawn: false,
    ...over,
  };
}

/** The one `BodyLayout` builder: nothing placed, sized or stepped. */
export function bodyLayout(over: Partial<BodyLayout> = {}): BodyLayout {
  return {
    orbit: null,
    at: null,
    size: null,
    orbit_step: null,
    angle_step: null,
    turns_from: null,
    ...over,
  };
}

/**
 * A save body as the core describes it: at `at`, `orbit` from its parent, of `size`. A star
 * with no parent at the centre is the primary and any other star is a star. A body about a
 * planet, given by id or by the planet itself, is a moon. A planet about a star is a planet
 * with a `parent`, whose `moon` bit stays off.
 */
export function saveBody(
  id: number,
  planetClass: string,
  at: [number, number],
  orbit: number,
  size: number,
  parent: PlanetSummary | number | null = null,
): PlanetSummary {
  const layout = bodyLayout({
    orbit: { min: orbit, max: orbit },
    at,
    size: { min: size, max: size },
  });
  const parentId = typeof parent === "object" && parent !== null ? parent.id : parent;
  const aboutAStar =
    typeof parent === "object" &&
    parent !== null &&
    (parent.role === "primary" || parent.role === "star");
  const star = isStarBody(planetClass, new Map(), new Map());
  const moon = !star && parentId !== null && !aboutAStar;
  const role: BodyRole = star
    ? parentId === null && orbit === 0
      ? "primary"
      : "star"
    : moon
      ? "moon"
      : "planet";
  return planetSummary({ id, class: planetClass, parent: parentId, moon, role, orbit, layout });
}

/** Where a body `orbit` out at `angle` degrees from `from` stands, as the save writes its point. */
function about(from: [number, number], orbit: number, angle: number): [number, number] {
  const a = (angle * Math.PI) / 180;
  return [from[0] + orbit * Math.cos(a), from[1] + orbit * Math.sin(a)];
}

/** Where the bodies of `orbitSystem` stand, in save units about its centre. */
export const ORBIT_SYSTEM_AT = (() => {
  const planet = about([0, 0], 60, 30);
  return {
    planet,
    firstMoon: about(planet, 15, 90),
    secondMoon: about(planet, 20, 200),
    lonePlanet: about([0, 0], 100, 120),
    asteroid: about([0, 0], 124, 300),
  };
})();

/**
 * A save system with moons and belts: star 1 at the centre; planet 2 at 60 and 30° with moons 3
 * (15 at 90°) and 4 (20 at 200°); planet 5 at 100 and 120°; asteroid 6 at 124 and 300°, on the
 * rocky belt at 120; an icy belt at 170; inner radius 200. `orbitClasses` gives their classes.
 */
export function orbitSystem(over: Partial<SystemDetails> = {}): SystemDetails {
  const at = ORBIT_SYSTEM_AT;
  return systemDetails({
    id: 140,
    planets: [
      saveBody(1, "pc_g_star", [0, 0], 0, 30),
      saveBody(2, "pc_continental", at.planet, 60, 16),
      saveBody(3, "pc_barren", at.firstMoon, 15, 5, 2),
      saveBody(4, "pc_barren_cold", at.secondMoon, 20, 6, 2),
      saveBody(5, "pc_arid", at.lonePlanet, 100, 12),
      saveBody(6, "pc_asteroid", at.asteroid, 124, 3),
    ],
    belts: [
      { kind: "rocky_asteroid_belt", inner_radius: 120 },
      { kind: "icy_asteroid_belt", inner_radius: 170 },
    ],
    inner_radius: 200,
    ...over,
  });
}

/**
 * `orbitSystem` with planet 2, at 60 and 30°, as its main star, off the centre as a binary's may
 * stand; its star 1 stays a star.
 */
export function offCentreMainStar(over: Partial<SystemDetails> = {}): SystemDetails {
  const system = orbitSystem(over);
  const planets = system.planets.map((p) => ({
    ...p,
    role: p.id === 2 ? ("primary" as const) : p.role === "primary" ? ("star" as const) : p.role,
  }));
  return { ...system, planets };
}

/** The planet classes of `orbitSystem`'s bodies: a star, four worlds and an asteroid. */
export function orbitClasses(): Map<string, PlanetClassView> {
  const worlds = ["pc_continental", "pc_barren", "pc_barren_cold", "pc_arid"];
  return new Map([
    ["pc_g_star", planetClassView("pc_g_star")],
    ...worlds.map((key): [string, PlanetClassView] => [key, planetClassView(key, false)]),
    ["pc_asteroid", { ...planetClassView("pc_asteroid", false), asteroid: true }],
  ]);
}

/** Every planet named `P<id>`, so a menu or a lock label can say which one it means. */
export function namedPlanets(planets: PlanetSummary[]): PlanetSummary[] {
  return planets.map((p) => ({ ...p, name: name(`P${p.id}`), name_key: `P${p.id}` }));
}

/** System 0, Sol, with one icy belt at 80 and nothing else. */
export function solWithBelt(): SystemDetails {
  return systemDetails({ id: 0, belts: [{ kind: "icy_asteroid_belt", inner_radius: 80 }] });
}

/**
 * The star classes the game rolls, as `class key -> its star bodies`, and the planet classes of
 * those bodies and of any `worlds` beside them: what the game data store holds for a star class
 * picker.
 */
export function starClassesOf(
  stars: Record<string, string[]>,
  worlds: string[] = [],
): { starClasses: Map<string, StarClassView>; planetClasses: Map<string, PlanetClassView> } {
  const bodies = [...new Set(Object.values(stars).flat())];
  return {
    starClasses: new Map(
      Object.entries(stars).map(([key, keys]) => [key, starClassView(key, ...keys)]),
    ),
    planetClasses: new Map([
      ...bodies.map((key): [string, PlanetClassView] => [key, planetClassView(key)]),
      ...worlds.map((key): [string, PlanetClassView] => [key, planetClassView(key, false)]),
    ]),
  };
}

/** The one `FleetSummary` builder: one ownerless military ship with no power. */
export function fleetSummary(over: Partial<FleetSummary> = {}): FleetSummary {
  return {
    id: 1,
    name: name("NAME_Fleet"),
    name_key: "NAME_Fleet",
    owner: null,
    military: true,
    military_power: 0,
    ships: 1,
    order: null,
    planet_killer: false,
    disabled_ships: 0,
    ship_sizes: [],
    works: [],
    ...over,
  };
}

/** The one `StarbaseSummary` builder: an ownerless outpost at the centre. */
export function starbaseSummary(over: Partial<StarbaseSummary> = {}): StarbaseSummary {
  return {
    id: 1,
    level: "starbase_level_outpost",
    kind: "starbase_outpost",
    name: name("NAME_Starbase"),
    name_key: "NAME_Starbase",
    owner: null,
    modules: [],
    buildings: [],
    shipyard: false,
    hull: 0,
    max_hull: 0,
    at: [0, 0],
    planet: null,
    culture: null,
    ...over,
  };
}

/** The one `ShipSizeView` builder: a hull with no icon and no role. */
export function shipSizeView(key: string, over: Partial<ShipSizeView> = {}): ShipSizeView {
  return { key, icon: null, icon_frame: null, role: null, ...over };
}

/** The one `StarbaseLevelView` builder: a level with no glyph that draws `station_entity`. */
export function starbaseLevelView(
  key: string,
  over: Partial<StarbaseLevelView> = {},
): StarbaseLevelView {
  return {
    key,
    ship_size: null,
    icon_frame: null,
    empire_shield: false,
    station_entity: null,
    scales_with_planet: false,
    map_icon: true,
    waystation: false,
    owner_built: false,
    ...over,
  };
}

/** A belt kind as the game data lists it: a plain rocky belt unless `over` says otherwise. */
export function beltKind(
  key: string,
  name: string,
  over: Partial<BeltKindView> = {},
): BeltKindView {
  return { key, name, look: "rocky", emissive: false, width: 1, density: 1, ...over };
}

/** A star class the game rolls, localised, whose stars are `planetKeys` in that order. */
export function starClassView(key: string, ...planetKeys: string[]): StarClassView {
  return {
    key,
    texture_key: `star_class:${key}`,
    icon_scale: 1,
    planet_keys: planetKeys,
    crisis_star_class: null,
    spawn_odds: 1,
    localised: true,
  };
}

/** `starClassView` for one of the regular stars the short lists offer. */
export function regularStarView(key: string, planetKey: string): StarClassView {
  return { ...starClassView(key, planetKey), regular: true };
}

/** A planet class with no art of its own: a star body when `star`, else a habitable world. */
export function planetClassView(
  key: string,
  star = true,
  terraformCandidate: string | null = null,
  over: Partial<PlanetClassView> = {},
): PlanetClassView {
  return {
    key,
    icon_sprite: null,
    habitable: !star,
    star,
    terraform_candidate: terraformCandidate,
    icon_large_sprite: null,
    atmosphere_color: null,
    atmosphere_intensity: null,
    atmosphere_width: null,
    change: star ? "never" : "uncolonised",
    models: 1,
    ...over,
  };
}

/** The one `PlanetPage` builder: an unowned, unsurveyed world with nothing on or around it. */
export function planetPage(over: Partial<PlanetPage> = {}): PlanetPage {
  return {
    id: 1207,
    name: name("NAME_Planet"),
    name_key: "NAME_Planet",
    label: detail("NAME_Planet"),
    class: "pc_continental",
    size: 16,
    entity_name: null,
    landscape: null,
    orbit: null,
    system: 1,
    parent: null,
    moons: [],
    deposits: [],
    planet_modifiers: [],
    timed_modifiers: [],
    surveyed_by: null,
    surveyors: [],
    station: null,
    owner: null,
    controller: null,
    colony: null,
    flags: 0,
    anomaly: null,
    terraforming: false,
    clearing: [],
    dig_site: null,
    ...over,
  };
}

/** The colony of a `PlanetPage`: 3,400 pops and two buildings, nothing else. */
export function colonyPage(over: Partial<PlanetPageColony> = {}): PlanetPageColony {
  return {
    id: 18,
    colonised: "2200.01.01",
    final_designation: null,
    designation: null,
    pops: 3400,
    species: [],
    districts: [],
    zones: [],
    buildings: ["building_factory_1", "building_foundry_1"],
    ...over,
  };
}
