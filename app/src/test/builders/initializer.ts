import type { InitPlanetView } from "../../generated/InitPlanetView";
import type { InitializerView } from "../../generated/InitializerView";
import { detail } from "./common";

/** The one `InitializerView` builder: a nameless key that places nothing. */
export function initializerView(over: Partial<InitializerView> = {}): InitializerView {
  return {
    name: "init_01",
    source: "C:/Stellaris/common/solar_system_initializers/00_initializers.txt",
    display_name: null,
    class: null,
    star_class: "sc_g",
    usage: null,
    empire_spawn: false,
    max_instances: null,
    flags: [],
    countries: [],
    spawns: [],
    planets: [],
    planet_count: 0,
    label: detail(over.name ?? "init_01"),
    mod_name: null,
    planet_span: { min: 0, max: 0 },
    asteroid_span: { min: 0, max: 0 },
    belts: 0,
    varies: false,
    ...over,
  };
}

/** One body an initializer places, of the class it names. */
export function initPlanetView(over: Partial<InitPlanetView> & { class: string }): InitPlanetView {
  return {
    name: null,
    size: null,
    orbit_distance: null,
    has_ring: false,
    count: { min: 1, max: 1 },
    home_planet: false,
    deposits: [],
    moons: [],
    ...over,
  };
}
