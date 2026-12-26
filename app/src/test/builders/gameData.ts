import type { GameDataSummary } from "../../generated/GameDataSummary";
import type { WorkshopLinks } from "../../generated/WorkshopLinks";

/** What a finished load reports: one install, one mod, and a registry count for every kind. */
export function gameDataSummary(over: Partial<GameDataSummary> = {}): GameDataSummary {
  return {
    install: "C:/Stellaris",
    user_dir: { path: "C:/Users/me/Documents/Paradox Interactive/Stellaris", source: "default" },
    version: "4.4.6",
    language: "english",
    language_fell_back: false,
    mods: [{ id: "1", name: "A mod", dir: "C:/mods/1", status: "loaded" }],
    initializers: 10,
    country_types: 3,
    star_classes: 2,
    sprites: 5,
    colors: 4,
    deposits: 6,
    planet_classes: 7,
    starbase_levels: 5,
    border: {
      system_radius: 5,
      hyperlane_thickness: 1,
      influence_max_distance_factor: 1.88,
      ownerless_system_radius: 30,
      ownerless_hyperlane_thickness: 20,
      ownerless_influence_max_distance_factor: 1.88,
      moon_scale: 0.7,
      name_min_width: 100,
      body_scale: 1,
    },
    system_radii: { min_inner: 150, inner_offset: 30, outer_offset: 100 },
    setting_ranges: {},
    belt_kinds: [],
    localisation_keys: 1000,
    top_leader_level: 10,
    diagnostics: [],
    largest_galaxy: { name: "huge", label: "Huge", num_stars: 1000 },
    generation: 0,
    watch: { watching: 0, paused: false, reason: null },
    ...over,
  };
}

/** The Workshop pages as the shell answers them. */
export function workshopLinks(): WorkshopLinks {
  const page = (id: string) => `https://steamcommunity.com/sharedfiles/filedetails/?id=${id}`;
  return {
    paint_a_galaxy: page("3532904115"),
    reserved_spawns: page("3762808682"),
    local_cluster: page("3634498401"),
  };
}
