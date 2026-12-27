import type { PlacedBody } from "../../../generated/PlacedBody";
import type { Ring } from "../../../lib/details/orbits";
import type { SceneBody } from "../bodies";
import type { SystemContext } from "../context";
import { NO_MARKS } from "../drag";

const NO_BELTS: never[] = [];

/** `ctx` with only `bodies`, and the orbit lines `lines` of the system's own. */
function withBodies(ctx: SystemContext, bodies: SceneBody[], lines: Ring[]): SystemContext {
  return {
    ...ctx,
    layout: { ...ctx.layout, bodies: bodies.map((body) => body.placement), lines },
    bodies,
    bodyById: new Map(bodies.map((body) => [body.placement.id, body])),
  };
}

/** The new planet `id` among its system's stars and planets, whose moons would only crowd them. */
function aboutStar(ctx: SystemContext, id: number): SystemContext {
  const bodies = ctx.bodies.filter(({ placement }) => !placement.moon || placement.id === id);
  return withBodies(ctx, bodies, ctx.layout.lines);
}

/** `planet` in the middle with its moons, the new one among them. */
function aboutPlanet(ctx: SystemContext, planet: SceneBody): SystemContext {
  const { x, y, id: host } = planet.placement;
  const bodies = ctx.bodies
    .filter(({ placement }) => placement.id === host || placement.parent === host)
    .map((body): SceneBody => {
      const { placement } = body;
      const { ring } = placement;
      return {
        ...body,
        placement: {
          ...placement,
          x: placement.x - x,
          y: placement.y - y,
          ring: placement.id === host || ring === null ? null : { ...ring, cx: 0, cy: 0 },
          ownLine: placement.id === host ? false : placement.ownLine,
        },
      };
    });
  const reach = bodies.map(({ placement: p }) => Math.hypot(p.x, p.y) + p.disc);
  return {
    ...withBodies(ctx, bodies, []),
    belts: NO_BELTS,
    rolled: [],
    viewRadius: Math.max(...reach),
  };
}

/**
 * `ctx`, the system with the new `body` in it, as the picture of where that goes shows it: a planet
 * among the system's others, a moon about its planet, with its own orbit marked.
 */
export function bodyPlace(ctx: SystemContext, body: PlacedBody["body"]): SystemContext {
  const placement = ctx.bodyById.get(body)?.placement;
  if (placement === undefined) return ctx;
  const host = placement.moon ? ctx.bodyById.get(placement.parent ?? -1) : undefined;
  const placed = host === undefined ? aboutStar(ctx, body) : aboutPlanet(ctx, host);
  return { ...placed, drag: { ...NO_MARKS, body } };
}
