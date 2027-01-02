/**
 * The leaders and species of the open save, and the ops that change an empire's leaders.
 * Command and argument names match `app/src-tauri/src/commands/leaders.rs`.
 */
import { invoke } from "./invoke";
import type { EmpireSpecies } from "../generated/EmpireSpecies";
import type { LeaderCandidates } from "../generated/LeaderCandidates";
import type { LeaderFace } from "../generated/LeaderFace";
import type { LeaderView } from "../generated/LeaderView";
import type { NewLeader } from "../generated/NewLeader";
import type { Op } from "../generated/Op";
import type { ParagonChoice } from "../generated/ParagonChoice";
import type { SpeciesView } from "../generated/SpeciesView";

/**
 * The living leaders save country `id` owns: its ruler, its council, the others and its envoys,
 * each by level and then name. Rejects as `get_leaders` does.
 */
export function getLeaders(id: number): Promise<LeaderView[]> {
  return invoke<LeaderView[]>("get_leaders", { id });
}

/**
 * The op that sets the level of `leader`, whom save country `country` owns, for `applyOp`. With game
 * data loaded it carries the first of the trait picks a raise brings. See `leader_level_op`.
 */
export function leaderLevelOp(country: number, leader: number, level: number): Promise<Op> {
  return invoke<Op>("leader_level_op", { country, leader, level });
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
