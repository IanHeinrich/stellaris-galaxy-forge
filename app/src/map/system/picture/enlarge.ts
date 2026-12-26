import type { SceneBody } from "../bodies";
import type { SystemContext } from "../context";
import { drawnDisc } from "../geometry";

/** How many times its own size a body of a picture is drawn, where it has the room. */
const LARGER = 2;

/**
 * `ctx` with its bodies drawn about twice as large at camera scale `scale`, each no larger than
 * keeps it off its neighbours, as a planet at its own size is a few pixels of a small picture. A
 * body drawn from its model keeps its size, as does one a structure's model is built round.
 */
export function enlarged(ctx: SystemContext, scale: number): SystemContext {
  const built = new Set(ctx.structures.flatMap((s) => s.plate.on ?? []));
  const reach = ctx.bodies.map((b) => drawnDisc(b.placement.disc, scale, b.look));
  const bodies = ctx.bodies.map((body, i): SceneBody => {
    const { placement, look } = body;
    if (look.model !== null || built.has(placement.id)) return body;
    let factor = LARGER;
    ctx.bodies.forEach(({ placement: other }, j) => {
      if (i === j) return;
      const apart = Math.hypot(other.x - placement.x, other.y - placement.y);
      factor = Math.min(factor, apart / (reach[i] + reach[j]));
    });
    if (factor <= 1) return body;
    return { ...body, placement: { ...placement, disc: reach[i] * factor } };
  });
  return { ...ctx, bodies, bodyById: new Map(bodies.map((b) => [b.placement.id, b])) };
}
