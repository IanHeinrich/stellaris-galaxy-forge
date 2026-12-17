/**
 * Deleting a save's megastructure, a ring world whole, and the types a megastructure may change to.
 * Command and argument names match `app/src-tauri/src/commands/megastructure.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { EditResult } from "../generated/EditResult";

/**
 * Delete megastructure row `megastructure` of the open save as one edit, with the modifiers,
 * deposits and owner counters its type's dismantle takes back. Without game data the row goes
 * alone.
 */
export function deleteMegastructure(megastructure: number): Promise<EditResult> {
  return invoke<EditResult>("delete_megastructure", { megastructure });
}

/** Delete every ring world of save system `system` as one edit. */
export function deleteRingWorld(system: number): Promise<EditResult> {
  return invoke<EditResult>("delete_ring_world", { system });
}

/**
 * The types megastructure row `megastructure` of the open save may change to, its own included:
 * every stage of its build chain and of the chains linked to it. Empty without game data.
 */
export function getMegastructureTypeChoices(megastructure: number): Promise<string[]> {
  return invoke<string[]>("get_megastructure_type_choices", { megastructure });
}
