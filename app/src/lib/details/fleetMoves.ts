/** Moving a save's fleet and deleting it: the ops, and where a fleet moved without a point stands. */
import type { Op } from "../../generated/Op";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { VANILLA_SYSTEM_RADII } from "../../generated/constants";
import { msg, type MessageKey } from "../i18n";
import type { Point } from "./orbits";

export const DELETE_FLEET: MessageKey = "details.removal.delete_fleet";

export function deleteFleetOp(fleet: number): Op {
  return { type: "DeleteFleet", fleet };
}

/** Deletes fleets `ids` in one edit. */
export function deleteFleetsOp(ids: readonly number[]): Op {
  const what = msg("counts.fleet", { n: ids.length });
  return { type: "Batch", description: msg("ops.deleted", { what }), ops: ids.map(deleteFleetOp) };
}

/** Stands fleet `fleet` at `at` of `system`, in orbit of `body` where it is given. */
export function moveFleetOp(fleet: number, system: number, { x, y }: Point, body?: number): Op {
  return { type: "MoveFleet", fleet, system, at: [x, y], ...(body !== undefined && { body }) };
}

/** The body size up to which a fleet in orbit stands `ORBIT_STEP` off it along each axis. */
const SMALL_BODY = 10;
const ORBIT_STEP = 6;
/** How much further off it stands along each axis for each size above that. */
const ORBIT_STEP_PER_SIZE = 0.33;

/** Where a fleet in orbit of `body`, drawn at `at`, stands: off it by as much as in the game's saves. */
export function orbitPoint(body: Pick<PlanetSummary, "size">, at: Point): Point {
  const over = Math.max(0, (body.size ?? 0) - SMALL_BODY);
  const step = ORBIT_STEP + ORBIT_STEP_PER_SIZE * over;
  return { x: at.x + step, y: at.y + step };
}

/**
 * Where a fleet that stood at `at` stands in another system: the same point about its centre, drawn
 * in to `innerRadius` when it is further out.
 */
export function arrivalPoint([x, y]: readonly [number, number], innerRadius: number | null): Point {
  const out = Math.hypot(x, y);
  if (innerRadius === null || out <= innerRadius) return { x, y };
  return { x: (x / out) * innerRadius, y: (y / out) * innerRadius };
}

/** Where a fleet out of hyperspace, which stood in no system, stands: at `innerRadius` from the centre. */
export function entryPoint(innerRadius: number | null): Point {
  return { x: innerRadius ?? VANILLA_SYSTEM_RADII.min_inner, y: 0 };
}
