/**
 * Reading one system, entity or planet of the open document, and searching it.
 * Command and argument names match `app/src-tauri/src/commands/entity.rs`.
 */
import { invoke } from "./invoke";
import type { EmpireSpecies } from "../generated/EmpireSpecies";
import type { EntityAddr } from "../generated/EntityAddr";
import type { EntityKind } from "../generated/EntityKind";
import type { EntitySchema } from "../generated/EntitySchema";
import type { EntitySource } from "../generated/EntitySource";
import type { EntityView } from "../generated/EntityView";
import type { GovernmentView } from "../generated/GovernmentView";
import type { LeaderCandidates } from "../generated/LeaderCandidates";
import type { LeaderFace } from "../generated/LeaderFace";
import type { LeaderView } from "../generated/LeaderView";
import type { MapKnowledge } from "../generated/MapKnowledge";
import type { NewBody } from "../generated/NewBody";
import type { NewLeader } from "../generated/NewLeader";
import type { Op } from "../generated/Op";
import type { ParagonChoice } from "../generated/ParagonChoice";
import type { OrbitPlacement } from "../generated/OrbitPlacement";
import type { PlanetMoveCheck } from "../generated/PlanetMoveCheck";
import type { PlanetMoveTargets } from "../generated/PlanetMoveTargets";
import type { ResourceAmount } from "../generated/ResourceAmount";
import type { SystemDetails } from "../generated/SystemDetails";
import type { PlanetPage } from "../generated/PlanetPage";
import type { SearchResult } from "../generated/SearchResult";
import type { SpeciesView } from "../generated/SpeciesView";
import type { SystemDetail } from "../generated/SystemDetail";

/** One system with its neighbours resolved. Rejects with `SgfError` when no save is open or `id` is unknown. */
export function getSystem(id: number): Promise<SystemDetail> {
  return invoke<SystemDetail>("get_system", { id });
}

/**
 * What matches `query` by id, name or what a system holds, best first, at most `limit` of each
 * kind, with every system the matches locate.
 */
export function search(query: string, limit = 20): Promise<SearchResult> {
  return invoke<SearchResult>("search", { query, limit });
}

/** One level of an entity: the children at `path`, each flagged when an op changed it. */
export function getEntity(addr: EntityAddr, path: string[] = []): Promise<EntityView> {
  return invoke<EntityView>("get_entity", { addr, path });
}

/** An entity's current bytes with the ranges an op changed. */
export function getEntitySource(addr: EntityAddr): Promise<EntitySource> {
  return invoke<EntitySource>("get_entity_source", { addr });
}

/** A save body's own Overview. Rejects with `not_found` on a scenario or for an absent planet. */
export function getPlanetPage(id: number): Promise<PlanetPage> {
  return invoke<PlanetPage>("get_planet_page", { id });
}

/**
 * What save country `id` has of each resource, in file order; `null` for a country that keeps none.
 * Rejects as `get_stored_resources` does.
 */
export function getStoredResources(id: number): Promise<ResourceAmount[] | null> {
  return invoke<ResourceAmount[] | null>("get_stored_resources", { id });
}

/**
 * The living leaders save country `id` owns: its ruler, its council, the others and its envoys,
 * each by level and then name. Rejects as `get_leaders` does.
 */
export function getLeaders(id: number): Promise<LeaderView[]> {
  return invoke<LeaderView[]>("get_leaders", { id });
}

/**
 * Calls `get_government`: save country `id`'s government and ethics, with whether it meets what
 * each civic asks when game data is loaded; `null` for a country without them.
 */
export function getGovernment(id: number): Promise<GovernmentView | null> {
  return invoke<GovernmentView | null>("get_government", { id });
}

/**
 * The op that sets the level of `leader`, whom save country `country` owns, for `applyOp`. With game
 * data loaded it carries the first of the trait picks a raise brings. See `leader_level_op`.
 */
export function leaderLevelOp(country: number, leader: number, level: number): Promise<Op> {
  return invoke<Op>("leader_level_op", { country, leader, level });
}

/**
 * How much of `systems`, or of the whole galaxy for `null`, save country `id` has visited and
 * surveyed. See `get_map_knowledge`.
 */
export function getMapKnowledge(
  id: number,
  systems: readonly number[] | null,
): Promise<MapKnowledge> {
  return invoke<MapKnowledge>("get_map_knowledge", { id, systems });
}

/**
 * The op that surveys every body of `systems` for save country `country`, or takes its survey off
 * them, for `applyOp`. See `survey_op`.
 */
export function surveyOp(country: number, systems: number[], surveyed: boolean): Promise<Op> {
  return invoke<Op>("survey_op", { country, systems, surveyed });
}

/**
 * The living leaders save country `id` may hire, in file order, and the day the game rolled them.
 * Rejects as `get_leader_candidates` does.
 */
export function getLeaderCandidates(id: number): Promise<LeaderCandidates> {
  return invoke<LeaderCandidates>("get_leader_candidates", { id });
}

/**
 * Every paragon the install and its mods define, as the open save has them and save country
 * `country` can take them; none without game data. See `get_paragons`.
 */
export function getParagons(country: number): Promise<ParagonChoice[]> {
  return invoke<ParagonChoice[]>("get_paragons", { country });
}

/**
 * A leader of class `leaderClass` for save country `id`, rolled from `seed`, for an `AddLeader`.
 * See `roll_new_leader` for when it is `null` and what it refuses.
 */
export function rollNewLeader(
  id: number,
  leaderClass: string,
  seed: number,
): Promise<NewLeader | null> {
  return invoke<NewLeader | null>("roll_new_leader", { id, class: leaderClass, seed });
}

/**
 * Save body `id` and its moons as the details of a system that lists only them, for a body its
 * system's details don't list; `null` on a scenario or for an absent planet.
 */
export function getUnlistedBody(id: number, system: number): Promise<SystemDetails | null> {
  return invoke<SystemDetails | null>("get_unlisted_body", { id, system });
}

/** Where the save planets may move together, and which of them cannot move. */
export function planetMoveTargets(planets: number[]): Promise<PlanetMoveTargets> {
  return invoke<PlanetMoveTargets>("planet_move_targets", { planets });
}

/**
 * Why moving `planets` to system `to` would be refused, or else the colonies and stations it takes
 * into another country's system.
 */
export function planetMoveCheck(
  planets: number[],
  to: number,
  at: OrbitPlacement | null = null,
): Promise<PlanetMoveCheck> {
  return invoke<PlanetMoveCheck>("planet_move_check", { planets, to, at });
}

/** The op that moves `planets` to system `to`, the first at `at` when given, for `applyOp`. */
export function planetMoveOp(
  planets: number[],
  to: number,
  at: OrbitPlacement | null = null,
): Promise<Op> {
  return invoke<Op>("planet_move_op", { planets, to, at });
}

/**
 * The save bodies as copies to paste, each planet with its moons; a moon whose planet is among them
 * goes with it. Rejects with `SgfError` for a star, a megastructure or habitat, a ring world segment
 * or a save before Stellaris 4.0.
 */
export function copyBodies(bodies: number[]): Promise<NewBody[]> {
  return invoke<NewBody[]>("copy_bodies", { bodies });
}

/**
 * The op that pastes `copies` into system `system`, a single copy at `at` when given, else each on
 * the next free orbit past the system's reach, for `applyOp`.
 */
export function pasteBodiesOp(
  system: number,
  copies: NewBody[],
  at: OrbitPlacement | null = null,
): Promise<Op> {
  return invoke<Op>("paste_bodies_op", { system, copies, at });
}

/**
 * The op that writes the save's wormhole pair between systems `a` and `b` again at fresh ids, for
 * `applyOp`. See `renumber_wormhole_op` for what it refuses.
 */
export function renumberWormholeOp(a: number, b: number): Promise<Op> {
  return invoke<Op>("renumber_wormhole_op", { a, b });
}

/** Species `id`: its traits, where its pops live and the other species of its family. */
export function getSpecies(id: number): Promise<SpeciesView> {
  return invoke<SpeciesView>("get_species", { id });
}

/** The portrait to draw a species with; `null` for none, and without game data. */
export function getSpeciesFace({
  id,
  portrait,
  class: of,
  gender,
}: SpeciesView): Promise<LeaderFace | null> {
  return invoke<LeaderFace | null>("get_species_face", { id, portrait, class: of, gender });
}

/** The species with pops in country `id`, its founder species first. */
export function getEmpireSpecies(id: number): Promise<EmpireSpecies[]> {
  return invoke<EmpireSpecies[]>("get_empire_species", { id });
}

/** The labelled fields of a kind; keys outside it render raw. */
export function getEntitySchema(kind: EntityKind): Promise<EntitySchema> {
  return invoke<EntitySchema>("get_entity_schema", { kind });
}
