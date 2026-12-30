/**
 * The planets and moons of the open save: reading, moving, copying, pasting and adding them.
 * Command and argument names match `app/src-tauri/src/commands/bodies.rs` and `add_body.rs` there.
 */
import { invoke } from "./invoke";
import type { Added } from "../generated/Added";
import type { BodyClassPick } from "../generated/BodyClassPick";
import type { BodyLook } from "../generated/BodyLook";
import type { NewBody } from "../generated/NewBody";
import type { Op } from "../generated/Op";
import type { OrbitPlacement } from "../generated/OrbitPlacement";
import type { PlacedBody } from "../generated/PlacedBody";
import type { PlanetMoveCheck } from "../generated/PlanetMoveCheck";
import type { PlanetMoveTargets } from "../generated/PlanetMoveTargets";
import type { PlanetPage } from "../generated/PlanetPage";
import type { SystemDetails } from "../generated/SystemDetails";

/** A save body's own Overview. Rejects with `not_found` on a scenario or for an absent planet. */
export function getPlanetPage(id: number): Promise<PlanetPage> {
  return invoke<PlanetPage>("get_planet_page", { id });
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

/** A body to roll into a system of the open save. */
export interface BodyAsk {
  system: number;
  /** The planet it is a moon of; null for a planet. */
  parent: number | null;
  /** Null for a class drawn at its orbit. */
  class: string | null;
  /** Null for one drawn from its class's range. */
  size: number | null;
  /** Where it stands about what it orbits, the angle in degrees. */
  radius: number;
  angle: number;
  seed: number;
  /** Null for the look a body is added with where none was asked for. */
  look: BodyLook | null;
}

/** Calls `add_body`: rolls `ask`'s body into its system. The command's doc says what it refuses. */
export function addBody(ask: BodyAsk): Promise<Added> {
  return invoke<Added>("add_body", { ...ask });
}

/** Calls `show_new_body`: `ask`'s system with the body `addBody` adds. Nothing is written. */
export function showNewBody(ask: BodyAsk): Promise<PlacedBody> {
  return invoke<PlacedBody>("show_new_body", { ...ask });
}

/**
 * The classes a planet, or with `moon` a moon, added to a save may take, each with its name and
 * the sizes a random one is drawn from, by name; empty without game data.
 */
export function getBodyClasses(moon: boolean): Promise<BodyClassPick[]> {
  return invoke<BodyClassPick[]>("get_body_classes", { moon });
}
