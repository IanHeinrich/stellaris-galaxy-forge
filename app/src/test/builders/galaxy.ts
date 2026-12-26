import type { GalaxySettings } from "../../generated/GalaxySettings";
import type { SystemNode } from "../../generated/SystemNode";
import { newFeZone } from "../../lib/scenario/feZone";
import { name } from "./common";

/** The one `GalaxySettings` builder: what the 4.6 sample's `galaxy` block holds. */
export function galaxySettings(over: Partial<GalaxySettings> = {}): GalaxySettings {
  return {
    template: "medium",
    shape: "elliptical",
    num_empires: 1,
    num_advanced_empires: 2,
    num_fallen_empires: 2,
    num_marauder_empires: 2,
    num_nomad_empires: 2,
    habitability: 0.25,
    primitive: 0.25,
    resource_abundance: 1,
    num_gateways: 1,
    num_wormhole_pairs: null,
    num_hyperlanes: 0.75,
    difficulty: "commodore",
    difficulty_adjusted_ai_modifiers: false,
    scaling: "scaling_off",
    crisis_type: "all",
    crises: 4,
    mid_game_start: 100,
    end_game_start: 200,
    victory_year: 300,
    cosmic_storm_early_game_spawn_chance_scale: 1,
    cosmic_storm_mid_game_spawn_chance_scale: 1,
    cosmic_storm_late_game_spawn_chance_scale: 1,
    cosmic_storm_early_game_spawn_max_cap: 2,
    cosmic_storm_mid_game_spawn_max_cap: 5,
    cosmic_storm_late_game_spawn_max_cap: 8,
    cosmic_storm_spawn_cooldown_scale: 1,
    cosmic_storm_devastation: 1,
    voidworms_scaling: 1,
    cutholoids_scaling: 1,
    fallen_empire_strength_scale: 1,
    aggressiveness: "high",
    technology: 1,
    traditions: 1,
    technology_difficulty_scale: "scaling_normal",
    naval_capacity_mult: 1,
    command_limit_galaxy_mult: 1,
    logistic_ceiling: null,
    logistic_ceiling_v2: 5,
    growth_scale: 0.25,
    logistics_fleet_upkeep_costs: 1,
    logistics_planet_deficit_costs: 1,
    ideology_reach_scaling: 1,
    ironman: false,
    core_radius: 100,
    ...over,
  };
}

/** The one `SystemNode` builder: every test that needs one starts from these defaults. */
export function systemNode(over: Partial<SystemNode> = {}): SystemNode {
  return {
    id: 0,
    name: name("NAME_System"),
    x: 0,
    y: 0,
    star_class: "sc_g",
    lanes: [],
    nebula: null,
    bypass_ids: [],
    planet_count: 0,
    initializer: "",
    spawn_weight: null,
    spawn_modifiers: [],
    spawn_script: null,
    fe_zone: null,
    fe_link: { custom: false, id: null, to: [] },
    wormhole_pair: null,
    marauder: null,
    spawn_design: null,
    prevented: [],
    position_range: false,
    flags: [],
    owner: null,
    added: false,
    ...over,
  };
}

/** Lanes from a system to each of `ids`, of no stated length. */
export function lanesTo(...ids: number[]): SystemNode["lanes"] {
  return ids.map((to) => ({ to, length: 0, bridge: false, stale: false }));
}

/** A system named `S<id>` at (x, y), laned to each of `to`. */
export function placedNode(id: number, x: number, y: number, to: number[] = []): SystemNode {
  return systemNode({ id, name: name(`S${id}`), x, y, lanes: lanesTo(...to) });
}

/** An anchor at (x, y) whose ring lies east at 40, taking custom connections under `linkId`. */
export function zoneAnchor(id: number, x: number, y: number, linkId: number): SystemNode {
  return {
    ...placedNode(id, x, y),
    fe_zone: newFeZone("e"),
    fe_link: { custom: true, id: linkId, to: [] },
  };
}

/** A system at (x, y) linked to the zones taking each of `ids`. */
export function feLinkedNode(id: number, x: number, y: number, ...ids: number[]): SystemNode {
  return { ...placedNode(id, x, y), fe_link: { custom: false, id: null, to: ids } };
}

/** Systems keyed by id, as the galaxy store holds them. */
export function byId(...nodes: SystemNode[]): Map<number, SystemNode> {
  return new Map(nodes.map((s) => [s.id, s]));
}
