import type { AmbientObjectView } from "../generated/AmbientObjectView";
import type { RowOrigin } from "../generated/RowOrigin";
import type { StructureSpawn } from "../generated/StructureSpawn";
import type { Arrangement } from "../generated/Arrangement";
import type { StarType } from "../generated/StarType";
import type { BackupRow } from "../generated/BackupRow";
import type { CampaignListing } from "../generated/CampaignListing";
import type { ClusterMember } from "../generated/ClusterMember";
import type { ClusterPick } from "../generated/ClusterPick";
import type { SpecialCluster } from "../generated/SpecialCluster";
import type { SaveFile } from "../generated/SaveFile";
import type { ScenarioListing } from "../generated/ScenarioListing";
import type { CampaignRow, LatestRow, SaveRow, ScenarioRow } from "../lib/openRows";
import type { BeltKindView } from "../generated/BeltKindView";
import type { BodyLayout } from "../generated/BodyLayout";
import type { BodyRole } from "../generated/BodyRole";
import type { CountryNode } from "../generated/CountryNode";
import type { Flag } from "../generated/Flag";
import type { ExportReport } from "../generated/ExportReport";
import type { EmpireGovernment } from "../generated/EmpireGovernment";
import type { FleetSummary } from "../generated/FleetSummary";
import type { GalaxySettings } from "../generated/GalaxySettings";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { HistoryEntry } from "../generated/HistoryEntry";
import type { GovernmentView } from "../generated/GovernmentView";
import type { InitPlanetView } from "../generated/InitPlanetView";
import type { Issue } from "../generated/Issue";
import type { MegastructureFit } from "../generated/MegastructureFit";
import type { MegastructureSummary } from "../generated/MegastructureSummary";
import type { MegastructureSwap } from "../generated/MegastructureSwap";
import type { MegastructureView } from "../generated/MegastructureView";
import type { InitializerView } from "../generated/InitializerView";
import type { KnownProblem } from "../generated/KnownProblem";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LeaderView } from "../generated/LeaderView";
import type { NameTemplate } from "../generated/NameTemplate";
import type { PaintModView } from "../generated/PaintModView";
import type { PickSummary } from "../generated/PickSummary";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { PlanetPage } from "../generated/PlanetPage";
import type { PlanetPageColony } from "../generated/PlanetPageColony";
import type { PlanetSummary } from "../generated/PlanetSummary";
import type { SaveMeta } from "../generated/SaveMeta";
import type { ScenarioSummary } from "../generated/ScenarioSummary";
import type { SpeciesTraitView } from "../generated/SpeciesTraitView";
import type { SpeciesView } from "../generated/SpeciesView";
import type { StarbaseLevelView } from "../generated/StarbaseLevelView";
import type { StarbaseSummary } from "../generated/StarbaseSummary";
import type { StarClassView } from "../generated/StarClassView";
import type { SystemDetails } from "../generated/SystemDetails";
import type { SystemNode } from "../generated/SystemNode";
import type { WorkshopLinks } from "../generated/WorkshopLinks";
import { isStarBody } from "../lib/details/starBody";
import { newFeZone } from "../lib/scenario/feZone";
import { messageText, msg, type MessageRef } from "../lib/i18n";

/** A plain localisation key as a name template, which is what the save writes for most nodes. */
export function name(key: string): NameTemplate {
  return { key, literal: false, variables: [] };
}

/** The one `SaveMeta` builder: the header of the 4.4 sample save, without the 4.5 extras. */
export function saveMeta(over: Partial<SaveMeta> = {}): SaveMeta {
  return {
    name: "Test Empire",
    date: "2206.11.16",
    version: "Pegasus v4.4.6",
    ironman: false,
    planets: null,
    fleets: null,
    color: null,
    version_revision: null,
    required_dlcs: [],
    portrait: null,
    flag: null,
    ...over,
  };
}

/** The one `ScenarioSummary` builder: a header that states nothing. */
export function scenarioSummary(over: Partial<ScenarioSummary> = {}): ScenarioSummary {
  const none = { default: null, max: null };
  return {
    priority: null,
    radius: null,
    core_radius: null,
    supports_shape: [],
    empires: none,
    advanced_empires: none,
    fallen_empires: none,
    marauder_empires: none,
    nomad_empires: none,
    colonizable_planet_odds: null,
    primitive_odds: null,
    num_gateways: null,
    num_wormhole_pairs: null,
    num_nebulas: null,
    num_hyperlanes: null,
    crisis_strength: null,
    extra_crisis_strength: [],
    ...over,
  };
}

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

/** The one `Issue` builder: a warning on no system, a finding the validator would make again. */
export function appIssue(over: Partial<Issue> = {}): Issue {
  return {
    severity: "warning",
    code: "system_isolated",
    message: detail(""),
    systems: [],
    note: false,
    ...over,
  };
}

/** The report of an export that carried everything over; a test adds what it left out. */
export function exportReport(over: Partial<ExportReport> = {}): ExportReport {
  return {
    seats: 17,
    home_initializers: [],
    dropped: { wormhole_pairs: 0, gateways: 0, lgates: 0 },
    by_category: [
      { category: "home", systems: 17 },
      { category: "generic", systems: 774 },
    ],
    sources: [],
    fallen_empire_zones: 0,
    fallen_empires: [],
    player_seat: null,
    player_seat_kind: null,
    omitted: [],
    setup_from_save: false,
    ...over,
  };
}

/** The one `PaintModView` builder: the mod installed, enabled, with its submod beside it. */
export function paintModView(over: Partial<PaintModView> = {}): PaintModView {
  return {
    scenarios_dir: "C:/mods/pag/map/setup_scenarios",
    enabled: true,
    reserved_spawns: true,
    ...over,
  };
}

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

/** An ambient object view of `key`, named from it, drawn by a model, and placed by no initializer. */
export function ambientObjectView(
  key: string,
  over: Partial<AmbientObjectView> = {},
): AmbientObjectView {
  return {
    key,
    name: key,
    entity: `${key}_entity`,
    selectable: true,
    show_name: true,
    description: null,
    portrait: `model:none:${key}_entity`,
    placed_by: [],
    ...over,
  };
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

/** The one `MegastructureSummary` builder: an ownerless row of `kind` at the centre. */
export function megastructureSummary(
  over: Partial<MegastructureSummary> & { kind: string },
): MegastructureSummary {
  return { id: 1, owner: null, planet: null, at: [0, 0], culture: null, ...over };
}

/**
 * Where a scenario row comes from: its initializer for a null `id`, else its system's own block
 * under `id`, edited where it stands unless `editable` is false.
 */
export function rowOrigin(id: number | null, editable = true): RowOrigin {
  return id === null ? { from: "initializer" } : { from: "effect", id, editable };
}

/** What a scenario says of a megastructure row from `origin`: it stands at the centre, surely. */
export function structureSpawn(
  origin: RowOrigin,
  over: Partial<StructureSpawn> = {},
): StructureSpawn {
  return { always: true, place: { kind: "centre" }, origin, ...over };
}

/**
 * The one `MegastructureView` builder: a type that draws `entity` where its row stands, added
 * on any body. Unless `over` says, it floats free as the game draws its model and offset.
 */
export function megastructureTypeView(
  key: string,
  over: Partial<MegastructureView> = {},
): MegastructureView {
  const view: Omit<MegastructureView, "floats_free" | "floats_free_on_star"> = {
    key,
    entity: `${key}_entity`,
    construction_entity: null,
    entity_offset: [0, 0],
    place_entity_on_planet_plane: false,
    scales_with_planet: false,
    construction_scale: 1,
    build_type: "around_planet",
    bypass_type: null,
    upgrade_from: [],
    rotate_to_center: true,
    produces: [],
    country_modifier: [],
    country_effects: [],
    construction_summary: [],
    habitat: false,
    habitat_orbital: false,
    host_planet: false,
    removes_host_moons: false,
    ring_world_refused: null,
    ring_world_radius: null,
    ring_world_refused_stages: [],
    portrait: null,
    category: null,
    ruined_orbital_ring: false,
    spawns_starbase: false,
    activates_gateway: false,
    sets_has_megastructure: false,
    may_stand_on_star: false,
    planet_possible_star: false,
    planet_only: false,
    script_only: false,
    turns_into: [],
    swaps: [],
    offer: { offer: "offered" },
    placement: { place: "body", star_only: false },
    planet_change: null,
    dismantle: { modifiers: [], deposits: [], variables: [] },
    source: null,
    base_game: true,
    variant_of: null,
    ring_world: false,
    ...over,
  };
  const [dx, dy] = view.entity_offset;
  return {
    ...view,
    floats_free: over.floats_free ?? !view.scales_with_planet,
    floats_free_on_star:
      over.floats_free_on_star ?? (!view.scales_with_planet && (dx !== 0 || dy !== 0)),
  };
}

/** The one `MegastructureSwap` builder: a swap into `into` that asks nothing. */
export function megastructureSwap(
  into: string,
  over: Partial<MegastructureSwap> = {},
): MegastructureSwap {
  return {
    into,
    flags: [],
    no_flags: [],
    classes: null,
    not_classes: [],
    resolved: true,
    ...over,
  };
}

/**
 * The shell's fits for a spot: each of `kinds` offered as itself at the point (0, 0), with no
 * refusal, as `over` changes it by kind.
 */
export function megastructureFits(
  kinds: Iterable<string>,
  over: Readonly<Record<string, Partial<MegastructureFit>>> = {},
): ReadonlyMap<string, MegastructureFit> {
  return new Map(
    [...kinds].map((kind) => [
      kind,
      {
        kind,
        variant: kind,
        place: { place: "free", x: 0, y: 0 },
        refusal: null,
        host_moons: { kind: "kept" },
        with_orbital: false,
        ...over[kind],
      },
    ]),
  );
}

/**
 * The star classes Gigastructural Engineering's `giga_is_<x>_star_for_megas` triggers name, in
 * the order its completions test them. B takes Real Space's supergiants too.
 */
export const GIGA_STAR_CLASSES: readonly (readonly [string, readonly string[]])[] = [
  ["b", ["pc_b_star", "pc_m_super_star", "pc_k_super_star"]],
  ["m_giant", ["pc_m_giant_star"]],
  ["a", ["pc_a_star"]],
  ["f", ["pc_f_star"]],
  ["g", ["pc_g_star"]],
  ["k", ["pc_k_star"]],
  ["m", ["pc_m_star"]],
];

/**
 * The swaps Gigastructural Engineering's star-scaled completions write, into
 * `<prefix>_<class>_star`. Under `scaling`, one per star class as an `if`/`else_if` chain, each
 * asking that none of the earlier classes held. `o` first tests an O star whatever the flags, as
 * the Dyson Sphere, Matrioshka Brain and Star Lifter do. `basic` is the type the `else` swaps to
 * without the flag, as the Dyson Swarm's `_basic`. `skip` leaves out classes the stage itself
 * is for, as the Matrioshka Brain's G.
 */
export function gigaStarSwaps(
  prefix: string,
  {
    scaling,
    o = false,
    basic,
    skip = [],
  }: { scaling: string; o?: boolean; basic?: string; skip?: readonly string[] },
): MegastructureSwap[] {
  const swaps: MegastructureSwap[] = [];
  if (o) swaps.push(megastructureSwap(`${prefix}_o_star`, { classes: ["pc_o_star"] }));
  const earlier: string[] = [];
  for (const [star, classes] of GIGA_STAR_CLASSES) {
    if (skip.includes(star)) continue;
    swaps.push(
      megastructureSwap(`${prefix}_${star}_star`, {
        flags: [scaling],
        classes: [...classes],
        not_classes: [...earlier],
      }),
    );
    earlier.push(...classes);
  }
  if (basic !== undefined) swaps.push(megastructureSwap(basic, { no_flags: [scaling] }));
  return swaps;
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
    ...over,
  };
}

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
    count: 1,
    home_planet: false,
    deposits: [],
    moons: [],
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

/**
 * Matches a description that reads `text` in English, for an expectation on an op or entry
 * that holds the message the core or the app sends.
 */
export function described(text: string) {
  return {
    asymmetricMatch: (actual: unknown) =>
      (typeof actual === "string" ? actual : messageText(actual as MessageRef)) === text,
    toString: () => "Described",
    toAsymmetricMatcher: () => `described(${JSON.stringify(text)})`,
  };
}

/** A test's own description of an edit: "Set {what}". */
export function said(what: string): MessageRef {
  return msg("ops.set", { what });
}

/** One step of the change log. */
export function historyEntry(
  seq = 1,
  description: MessageRef = said(`change ${seq}`),
): HistoryEntry {
  return { seq, description };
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

/** Flags named `names`, each set on day one, as a save's projections list them. */
export function dayOneFlags(...names: string[]): Flag[] {
  return names.map((name) => ({ name, value: { kind: "plain", date: 62808000 } }));
}

/** The one `CountryNode` builder: an empire of a 4.4 save, with no map colours. */
export function countryNode(over: Partial<CountryNode> = {}): CountryNode {
  return {
    id: 7,
    name: name("NAME_Test_Empire"),
    name_key: "NAME_Test_Empire",
    country_type: "default",
    capital_system: 1,
    colony_count: 0,
    system_count: 2,
    colors: ["fixture_blue", "fixture_blue"],
    border_color: null,
    fill_color: null,
    use_map_color: false,
    painted_border: "fixture_blue",
    painted_fill: "fixture_blue",
    has_map_colors: false,
    flag_icon: null,
    flag_background: null,
    flags: [],
    ...over,
  };
}

/** The one `LeaderView` builder: a new scientist with no seat, posting or traits. */
export function leaderView(over: Partial<LeaderView> = {}): LeaderView {
  return {
    id: 14,
    name: name("HUM1_CHR_Haghonon"),
    renamable: true,
    class: "scientist",
    tier: "leader_tier_default",
    level: 1,
    experience: 0,
    age: 43,
    hired: "2200.01.01",
    traits: [],
    trait_picks: 0,
    portrait: "human",
    gender: "male",
    species: 1,
    design: null,
    ruler: false,
    heir: false,
    council_seat: null,
    posting: null,
    flags: [],
    ...over,
  };
}

/** The trait `leader_trait_<key>`, a scientist's that does nothing. */
export function leaderTraitView(
  key: string,
  label: string,
  over: Partial<LeaderTraitView> = {},
): LeaderTraitView {
  return {
    key: `leader_trait_${key}`,
    name: label,
    description: null,
    classes: ["scientist"],
    kind: "basic",
    tier: null,
    replaces: [],
    opposites: [],
    dlcs: [],
    effects: [],
    unlisted: [],
    per_empire: [],
    gain_effect: false,
    icon: `leader_trait:leader_trait_${key}`,
    source: null,
    ...over,
  };
}

/** The trait `trait_<key>`, a free one of any species that does nothing. */
export function speciesTraitView(
  key: string,
  label: string,
  over: Partial<SpeciesTraitView> = {},
): SpeciesTraitView {
  return {
    key: `trait_${key}`,
    name: label,
    description: null,
    kind: "other",
    climate: null,
    cost: 0,
    hidden: false,
    opposites: [],
    barred_classes: [],
    portraits: [],
    put_back_for: [],
    effects: [],
    unlisted: false,
    icon: `leader_trait:trait_${key}`,
    source: null,
    ...over,
  };
}

/** A humanoid species of no family that nobody has pops of. */
export function speciesView(over: Partial<SpeciesView> = {}): SpeciesView {
  return {
    id: 5,
    name: name("SPEC_Korinth"),
    class: "HUM",
    portrait: "human",
    gender: "not_set",
    traits: [],
    pops: 0,
    empires: [],
    base: null,
    relatives: [],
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

/** The campaign folder every Open screen test lists. */
export const DIR = "C:/saves/terran";

export function saveFile(over: Partial<SaveFile> = {}): SaveFile {
  return {
    path: `${DIR}/2206.11.16.sav`,
    campaign: "terran_1",
    file_name: "2206.11.16.sav",
    meta: saveMeta({ name: "Terran Federation", planets: 1, fleets: 7 }),
    modified: 200,
    size: 4096,
    cloud: false,
    ...over,
  };
}

/** The Terran save's backup of 8 December 2020, made by a save that changed `edits`. */
export function backupRow(edits: string[] = [], over: Partial<BackupRow> = {}): BackupRow {
  const name = "2206.11.16.sav.bak-20201208-204000";
  return {
    path: `${DIR}/${name}`,
    file_name: name,
    replaced: "2020-12-08T20:40:00",
    size: 3 << 20,
    holds: { kind: "save", meta: saveMeta({ name: "Terran Federation" }) },
    kept: false,
    mark: null,
    record: { cause: { kind: "edits" }, changes: edits.map(detail), more: 0 },
    ...over,
  };
}

export function saveRow(over: Partial<SaveRow> = {}): SaveRow {
  return {
    kind: "save",
    key: "save:1",
    file: saveFile(),
    empire: "Terran Federation",
    title: "2206.11.16",
    sub: null,
    autosave: false,
    ...over,
  };
}

export function scenarioListing(over: Partial<ScenarioListing> = {}): ScenarioListing {
  return {
    path: "C:/mods/a/map/setup_scenarios/a.txt",
    name: "a_galaxy",
    systems: 100,
    source: "install",
    mod_name: null,
    enabled: true,
    shadowed_by: null,
    modified: 10,
    size: 1024,
    error: null,
    summary: scenarioSummary(),
    painted: false,
    ...over,
  };
}

export function scenarioRow(over: Partial<ScenarioRow> = {}): ScenarioRow {
  return {
    kind: "scenario",
    key: "scenario:1",
    listing: scenarioListing(),
    group: "Install",
    subtitle: "100 systems · Stellaris",
    disabled: false,
    ...over,
  };
}

export const CAMPAIGN: CampaignListing = {
  dir: DIR,
  name: "terran_1",
  empire: "Terran Federation",
  file_names: ["2206.11.16.sav", "2206.06.01.sav", "2206.01.01.sav"],
  newest: 200,
  meta: saveMeta({ name: "Terran Federation", date: "2206.11.16" }),
  cloud: false,
};

export function campaignRow(): CampaignRow {
  return {
    kind: "campaign",
    key: `campaign:${DIR}`,
    campaign: CAMPAIGN,
    empire: "Terran Federation",
    subtitle: "v4.4.6 · 2206.11.16",
    count: "3 saves",
    expanded: true,
    loading: false,
    error: null,
  };
}

/** The terran campaign as the lists show it: two files and no header of its own. */
export function campaignListing(over: Partial<CampaignListing> = {}): CampaignListing {
  return { ...CAMPAIGN, file_names: ["2206.11.16.sav", "2206.01.01.sav"], meta: null, ...over };
}

export const TERRAN = campaignListing();

/** The All tab's latest save card for the terran campaign's newest save. */
export function latestRow(over: Partial<LatestRow> = {}): LatestRow {
  const path = `${DIR}/2206.11.16.sav`;
  return {
    kind: "latest",
    key: `latest:${path}`,
    campaign: CAMPAIGN,
    path,
    empire: "Terran Federation",
    subtitle: "2206.11.16 · v4.4.6 · 2206.11.16.sav",
    modified: 200,
    ...over,
  };
}
export const VOID = campaignListing({
  dir: "C:/saves/void",
  name: "void_2",
  empire: "Void Compact",
  file_names: ["2230.01.01.sav", "2229.01.01.sav"],
  newest: 100,
});

/** A terran save whose header says four planets and a blue empire. */
export function campaignSave(over: Partial<SaveFile> = {}): SaveFile {
  const meta = saveMeta({ name: "Terran Federation", planets: 4, fleets: 7, color: "blue" });
  return saveFile({ meta, ...over });
}

/** A scenario a mod lists. */
export function modScenario(over: Partial<ScenarioListing> = {}): ScenarioListing {
  return scenarioListing({ source: "mod", mod_name: "A Mod", ...over });
}

/** An Add system pick's card: one class M star with two to five planets, and nothing else. */
export function pickSummary(over: Partial<PickSummary> = {}): PickSummary {
  return {
    star_classes: [{ key: "sc_m", name: "Class M Star" }],
    star_description: null,
    planets: { min: 2, max: 5 },
    max_moons: 0,
    moons: "never",
    belts: { min: 0, max: 0 },
    belt_kinds: [],
    asteroids: { min: 0, max: 0 },
    named_bodies: [],
    notable_classes: [],
    modifiers: [],
    rings: "never",
    dlc: null,
    max_instances: null,
    in_galaxy: null,
    ...over,
  };
}

/** A Special menu cluster with its card: the Junk Ratlings, three systems and two lanes, none in the galaxy. */
export function clusterPick(
  over: Partial<SpecialCluster> = {},
  card: Partial<PickSummary> = {},
): ClusterPick {
  return {
    cluster: {
      key: "junk_ratlings",
      label: detail("Junk Ratlings"),
      story_kept: msg("core.cluster.junk_ratlings.story_kept"),
      layouts: ["ratling_1_1", "ratling_1_2", "ratling_1_3"],
      lanes: 2,
      in_galaxy: 0,
      dlc: null,
      ...over,
    },
    summary: pickSummary(card),
  };
}

/** One system of a cluster's roll, called `name`, whose place is taken. */
export function clusterMember(name: string, over: Partial<ClusterMember> = {}): ClusterMember {
  return { layout: "ratling_1_1", name, x: 0, y: 0, star_class: "sc_m", refused: null, ...over };
}

/** An arrangement of the builder: a close pair at the centre unless its stars are given. */
export function arrangement(
  layout: string,
  stars: number,
  name: string,
  share: number,
  over: Partial<Arrangement> = {},
): Arrangement {
  return {
    layout,
    stars,
    shape: stars === 3 ? "close_trio" : "close_pair",
    name,
    odds: share * 10,
    share,
    planets: { min: 3, max: 11 },
    diagram: {
      stars: Array.from({ length: stars }, (_, i) => ({
        x: i * 10 - 10,
        y: 0,
        orbit: 10,
        distant: false,
      })),
    },
    ...over,
  };
}

/** A star type a slot offers, named by its key, usual unless told. */
export function starType(key: string, usual = true): StarType {
  return { key, name: `Named ${key}`, usual, effects: false };
}

/** A message whose text is shown as it is: an error, an issue, a label or a diagnostic. */
export function detail(text: string): MessageRef {
  return msg("core.text", { text });
}

/** An empire's government: a democracy of two ethics, no civic judged. */
export function governmentView(over: Partial<EmpireGovernment> = {}): GovernmentView {
  return {
    held: {
      authority: "auth_democratic",
      ethics: ["ethic_militarist", "ethic_xenophile"],
      gestalt: false,
      civics: [],
      origin: "origin_default",
      seats: [],
      country_type: "default",
      nomadic: false,
      graphical_culture: null,
      founder: null,
      ...over,
    },
    kind: null,
    ethic_points: 3,
    civics: [],
  };
}

/** An edit that crashes Stellaris 4.7 and is turned off, whatever the op names. */
export function knownProblem(over: Partial<KnownProblem> = {}): KnownProblem {
  return {
    ops: ["DeleteMegastructure"],
    content: null,
    level: "off",
    harm: "crash",
    title: "Deleting a megastructure",
    issue: 412,
    version: "4.7",
    fixed_by_update: false,
    message: msg("errors.op.turned_off.crash.game", { version: "4.7" }),
    ...over,
  };
}
