import type { PlacedBody } from "../../../generated/PlacedBody";
import type { Ring } from "../../../lib/details/orbits";
import type { SceneBody } from "../bodies";
import type { SystemContext } from "../context";
import { NO_MARKS } from "../drag";
import { BODY_FLOOR_PX } from "../geometry";

const NO_BELTS: never[] = [];
/** The smallest the new body's disc radius is drawn, twice any other's, as the picture is of it. */
const NEW_BODY_FLOOR_PX = 2 * BODY_FLOOR_PX;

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

const large = (body: SceneBody): SceneBody => ({
  ...body,
  look: { ...body.look, floorPx: NEW_BODY_FLOOR_PX },
});

/**
 * `ctx`, the system with the new `body` in it, as the picture of where that goes shows it: a planet
 * among the system's others, a moon about its planet, with its own orbit marked.
 */
export function bodyPlace(ctx: SystemContext, body: PlacedBody["body"]): SystemContext {
  const placement = ctx.bodyById.get(body)?.placement;
  if (placement === undefined) return ctx;
  const host = placement.moon ? ctx.bodyById.get(placement.parent ?? -1) : undefined;
  const shown = { ...ctx, bodies: ctx.bodies.map((b) => (b.placement.id === body ? large(b) : b)) };
  const placed = host === undefined ? aboutStar(shown, body) : aboutPlanet(shown, host);
  return { ...placed, drag: { ...NO_MARKS, body } };
}
