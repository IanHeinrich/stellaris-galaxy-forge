/**
 * Adding, deleting and changing megastructures, habitats and ring worlds, and placing ambient objects.
 * Command and argument names match `app/src-tauri/src/commands/megastructures.rs`.
 */
import { invoke } from "./invoke";
import type { Added } from "../generated/Added";
import type { AddedMegastructure } from "../generated/AddedMegastructure";
import type { AddSpot } from "../generated/AddSpot";
import type { EditResult } from "../generated/EditResult";
import type { HostMoons } from "../generated/HostMoons";
import type { MegastructureFit } from "../generated/MegastructureFit";
import type { MegastructurePlace } from "../generated/MegastructurePlace";
import type { RingStage } from "../generated/RingStage";
import type { RingWorldClearing } from "../generated/RingWorldClearing";

/**
 * Calls `add_megastructure`: add a finished megastructure of type `kind` to system `system` at
 * `place`, changing its planet as its build does unless `keepPlanet`, and removing the planet's
 * moons when its build does and `moons` asks. The command's doc says what it decides and refuses.
 */
export function addMegastructure(
  system: number,
  kind: string,
  place: MegastructurePlace,
  keepPlanet: boolean,
  moons: HostMoons,
): Promise<AddedMegastructure> {
  return invoke<AddedMegastructure>("add_megastructure", {
    system,
    kind,
    place,
    keepPlanet,
    moons,
  });
}

/**
 * Calls `add_habitat`: add the habitat that finishing a megastructure of type `kind` leaves at
 * body `body` of system `system`. The command's doc says what it decides and refuses.
 */
export function addHabitat(system: number, body: number, kind: string): Promise<Added> {
  return invoke<Added>("add_habitat", { system, body, kind });
}

/**
 * Calls `add_ring_world`: add the ring world of megastructure type `kind` round the star of
 * system `system`, each quadrant at its stage in `stages`, clearing the system first with `clear`.
 * The command's doc says what it decides and refuses.
 */
export function addRingWorld(
  system: number,
  kind: string,
  stages: RingStage[],
  clear: boolean,
): Promise<Added> {
  return invoke<Added>("add_ring_world", { system, kind, stages, clear });
}

/** Calls `get_ring_world_clearing`: what clearing system `system` for a ring world takes. */
export function getRingWorldClearing(system: number): Promise<RingWorldClearing> {
  return invoke<RingWorldClearing>("get_ring_world_clearing", { system });
}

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

/**
 * Each type that goes at `spot` of system `system` of the open document, with the type Add writes
 * there, where its row stands and why the document would refuse it; see the command for which types
 * go where.
 */
export function getMegastructureFits(system: number, spot: AddSpot): Promise<MegastructureFit[]> {
  return invoke<MegastructureFit[]>("get_megastructure_fits", { system, spot });
}

/**
 * Calls `add_ambient_object`: an ambient object of type `kind` in system `system`, at `x`, `y`
 * about the system's main star. The command's doc says what it refuses.
 */
export function addAmbientObject(
  system: number,
  kind: string,
  x: number,
  y: number,
): Promise<Added> {
  return invoke<Added>("add_ambient_object", { system, kind, x, y });
}
