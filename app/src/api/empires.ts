/**
 * The empires of the open save: government, resources, map knowledge, pre-FTL ages and precursors.
 * Command and argument names match `app/src-tauri/src/commands/empires.rs`.
 */
import { invoke } from "./invoke";
import type { DiplomacyView } from "../generated/DiplomacyView";
import type { FederationView } from "../generated/FederationView";
import type { Powers } from "../generated/Powers";
import type { Standings } from "../generated/Standings";
import type { WarInHeaven } from "../generated/WarInHeaven";
import type { WarView } from "../generated/WarView";
import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { GovernmentView } from "../generated/GovernmentView";
import type { MapKnowledge } from "../generated/MapKnowledge";
import type { Op } from "../generated/Op";
import type { PrecursorPlanetChoice } from "../generated/PrecursorPlanetChoice";
import type { RelicsView } from "../generated/RelicsView";
import type { ResearchView } from "../generated/ResearchView";
import type { ResourceAmount } from "../generated/ResourceAmount";

/**
 * What save country `id` has of each resource, in file order; `null` for a country that keeps none.
 * Rejects as `get_stored_resources` does.
 */
export function getStoredResources(id: number): Promise<ResourceAmount[] | null> {
  return invoke<ResourceAmount[] | null>("get_stored_resources", { id });
}

/**
 * Calls `get_government`: save country `id`'s government and ethics, with whether it meets what
 * each civic asks when game data is loaded; `null` for a country without them.
 */
export function getGovernment(id: number): Promise<GovernmentView | null> {
  return invoke<GovernmentView | null>("get_government", { id });
}

/**
 * What save country `id` has researched and how each technology stands for it when game data is
 * loaded; `null` for a country that researches nothing. See `get_research`.
 */
export function getResearch(id: number): Promise<ResearchView | null> {
  return invoke<ResearchView | null>("get_research", { id });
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

/** The op that moves country `country` to `age`, for `applyOp`. See `pre_ftl_age_op`. */
export function preFtlAgeOp(country: number, age: string): Promise<Op> {
  return invoke<Op>("pre_ftl_age_op", { country, age });
}

/**
 * The op that takes country `country` out of the galaxy and leaves its homeworld as a civilisation
 * that destroys itself does, for `applyOp`. See `nuke_pre_ftl_op`.
 */
export function nukePreFtlOp(country: number): Promise<Op> {
  return invoke<Op>("nuke_pre_ftl_op", { country });
}

/**
 * What the open save's human empires hold of the install's precursors, and which precursors the
 * install can give one. See `get_empire_precursors` for how each empire is judged.
 */
export function getEmpirePrecursors(): Promise<EmpirePrecursors> {
  return invoke<EmpirePrecursors>("get_empire_precursors");
}

/**
 * The planets precursor `precursor`'s start can go on for country `country`, nearest its capital
 * first, each with why the give would refuse it. See `get_precursor_planets`.
 */
export function getPrecursorPlanets(
  country: number,
  precursor: string,
): Promise<PrecursorPlanetChoice[]> {
  return invoke<PrecursorPlanetChoice[]>("get_precursor_planets", { country, precursor });
}

/**
 * The op that gives country `country` precursor `precursor`, what its start places going on
 * planet `body`, for `applyOp`. See `add_precursor_op` for what it refuses.
 */
export function addPrecursorOp(
  country: number,
  precursor: string,
  body: number | null = null,
): Promise<Op> {
  return invoke<Op>("add_precursor_op", { country, precursor, body });
}

/**
 * The op that takes precursor `precursor` from country `country`, for `applyOp`. See
 * `remove_precursor_op` for what it refuses.
 */
export function removePrecursorOp(country: number, precursor: string): Promise<Op> {
  return invoke<Op>("remove_precursor_op", { country, precursor });
}

/**
 * The relics of save country `id` and of the other empires, with what each does for it when game
 * data is loaded; `null` for a country that can have none. See `get_relics`.
 */
export function getRelics(id: number): Promise<RelicsView | null> {
  return invoke<RelicsView | null>("get_relics", { id });
}

/**
 * How save country `id` stands with the empires it has met, in the game's words when game data is
 * loaded; `null` for a country that is no empire. See `get_diplomacy`.
 */
export function getDiplomacy(id: number): Promise<DiplomacyView | null> {
  return invoke<DiplomacyView | null>("get_diplomacy", { id });
}

/**
 * The wars, federations and fallen empires of the open save; none of each on a scenario. See
 * `get_powers`.
 */
export function getPowers(): Promise<Powers> {
  return invoke<Powers>("get_powers");
}

/** How the empires of the open save stand with each other, in blocs and two by two. See `get_standings`. */
export function getStandings(): Promise<Standings> {
  return invoke<Standings>("get_standings");
}

/** The fallen empires of the open save and how far its War in Heaven is. See `get_war_in_heaven`. */
export function getWarInHeaven(): Promise<WarInHeaven> {
  return invoke<WarInHeaven>("get_war_in_heaven");
}

/** War `id` of the open save. See `get_war` for what it refuses. */
export function getWar(id: number): Promise<WarView> {
  return invoke<WarView>("get_war", { id });
}

/** Federation `id` of the open save. See `get_federation` for what it refuses. */
export function getFederation(id: number): Promise<FederationView> {
  return invoke<FederationView>("get_federation", { id });
}
