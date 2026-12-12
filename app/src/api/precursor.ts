/**
 * Giving an empire of the open save a precursor. Command and argument names match
 * `app/src-tauri/src/commands/precursor.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { Op } from "../generated/Op";
import type { PrecursorPlanetChoice } from "../generated/PrecursorPlanetChoice";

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
