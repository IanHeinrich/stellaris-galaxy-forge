/** A save system's orbit lines: which a body keeps, which no body keeps, and the ops that keep or drop one. */
import type { Op } from "../../generated/Op";
import type { OrbitLine } from "../../generated/OrbitLine";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { SystemDetails } from "../../generated/SystemDetails";

/** What a body's orbit line field reads of it. */
export type LineBody = Pick<PlanetSummary, "orbit" | "parent" | "kept_line">;

/** Whether a body stands on an orbit a line can be kept at, rather than at its centre. */
export function hasLineOrbit(body: LineBody): boolean {
  return body.orbit !== null && body.orbit > 0;
}

/** The system's lines no body keeps at its orbit, in the order the system lists them. */
export function strayLines(details: SystemDetails): OrbitLine[] {
  const kept = new Set(details.planets.flatMap((p) => (p.kept_line === null ? [] : [p.kept_line])));
  return details.orbit_lines.filter((line) => !kept.has(line.id));
}

/** The op that takes line `line` off system `system`. */
export function removeLineOp(system: number, line: number): Op {
  return { type: "RemoveOrbitalLine", system, line };
}

/** The op that keeps a line at `body`'s orbit, or drops the one it keeps; `null` where it already is so. */
export function keptLineOp(system: number, body: LineBody, keep: boolean): Op | null {
  if (keep === (body.kept_line !== null)) return null;
  if (!keep) return body.kept_line === null ? null : removeLineOp(system, body.kept_line);
  if (body.orbit === null || !hasLineOrbit(body)) return null;
  return { type: "AddOrbitalLine", system, orbit: body.orbit, around: body.parent };
}

/**
 * `ops` with each repeat left out: bodies sharing an orbit keep one line, which the batch adds or
 * takes off once.
 */
export function distinctOps(ops: readonly (Op | null)[]): Op[] {
  const seen = new Set<string>();
  return ops.flatMap((op) => {
    if (op === null) return [];
    const key = JSON.stringify(op);
    if (seen.has(key)) return [];
    seen.add(key);
    return [op];
  });
}

/** How many of `bodies` with an orbit keep a line at it. */
export function keptSpread(bodies: readonly LineBody[]): { has: number; of: number } {
  const orbiting = bodies.filter(hasLineOrbit);
  return { has: orbiting.filter((b) => b.kept_line !== null).length, of: orbiting.length };
}
