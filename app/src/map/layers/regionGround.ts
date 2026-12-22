import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SystemNode } from "../../generated/SystemNode";
import type { TerritorySystem } from "../../lib/geometry/territory";

/** Where the systems a layer traced its regions from stand, and on which lanes, by id. */
export type Ground = Map<number, TerritorySystem>;

/** The systems as `TerritoryClient.regions` takes them, none of them owned. */
export function groundOf(systems: Iterable<SystemNode>): Ground {
  const ground: Ground = new Map();
  for (const { id, x, y, lanes } of systems) ground.set(id, { id, x, y, owner: null, lanes });
  return ground;
}

/** Whether a system stands where it stood, on the same lanes. */
function sameGround(a: TerritorySystem, b: SystemNode): boolean {
  if (a.x !== b.x || a.y !== b.y || a.lanes.length !== b.lanes.length) return false;
  return a.lanes.every((lane, i) => lane.to === b.lanes[i].to);
}

/** Whether `d` moves, reconnects, adds or removes a system, so regions traced on `ground` are out of date. */
export function groundMoved(ground: Ground, d: GalaxyDelta): boolean {
  return (
    (d.removed?.length ?? 0) > 0 ||
    d.systems.some((s) => {
      const was = ground.get(s.id);
      return !was || !sameGround(was, s);
    })
  );
}
