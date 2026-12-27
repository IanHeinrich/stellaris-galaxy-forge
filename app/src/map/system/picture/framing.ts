import { WORMHOLE_RADIUS } from "../../../lib/details/discs";
import type { SceneBody } from "../bodies";
import { fitScale } from "../camera";
import type { SystemContext } from "../context";
import {
  BODY_FLOOR_PX,
  HAZE_FLOOR_PX,
  drawnDisc,
  drawnHaze,
  drawnPoint,
  drawnRings,
  leastDisc,
  shownModel,
} from "../geometry";
import { lightReach } from "../layers/starLight";

/** What is kept clear round the system in its picture, in pixels. */
const EDGE_PX = 6;
/** What is kept clear between two bodies that would touch at the least size the system view draws, in pixels. */
const GAP_PX = 2;

/**
 * How far from the centre anything of `ctx` is drawn at camera scale `scale`, in save units. A model
 * larger than the system, such as a cloud round it, counts no further than the system view fits. A
 * star counts to the end of its light, so none is cut off.
 */
function drawnReach(ctx: SystemContext, scale: number): number {
  const reach = Math.max(
    ...ctx.bodies.map(
      ({ placement: { x, y, disc }, look }) => Math.hypot(x, y) + drawnDisc(disc, scale, look),
    ),
    ...drawnRings(ctx.layout, 1 / scale).map(({ cx, cy, radius }) => Math.hypot(cx, cy) + radius),
    ...ctx.belts.map((belt) => belt.outer),
    ...ctx.wormholes.map(({ x, y }) => Math.hypot(x, y) + WORMHOLE_RADIUS),
    ...ctx.structures.map((structure) => {
      const { x, y } = drawnPoint(structure, scale);
      return Math.hypot(x, y) + (shownModel(structure, scale)?.radius ?? 0);
    }),
  );
  const light = Math.max(
    0,
    ...ctx.bodies
      .filter(({ placement }) => placement.star)
      .map(({ placement: { x, y, disc }, look }) => {
        const reach = lightReach(look.flare, look.blackHole);
        return Math.hypot(x, y) + reach * drawnDisc(disc, scale, look);
      }),
  );
  return Math.max(light, reach > 0 ? Math.min(reach, ctx.viewRadius) : ctx.viewRadius);
}

/**
 * The bodies of `ctx` as a picture at camera scale `scale` draws them: at the system view's sizes,
 * but the least size of each, and of its haze, no larger than leaves a gap between it and any body
 * it stands clear of.
 */
function keptApart(ctx: SystemContext, scale: number): SceneBody[] {
  const least = leastDisc(scale);
  const drawn = ctx.bodies.map(({ placement, look, atmosphere }) => {
    const reach = drawnDisc(placement.disc, scale, look);
    const own = reach > least ? reach : Math.min(placement.disc, reach);
    // As its class's haze stands to its disc, with no least width.
    const haze = drawnHaze({ atmosphere, look: { ...look, hazePx: 0 } }, own, scale);
    return { reach, own, clear: own + haze };
  });
  const apart = ({ placement: a }: SceneBody, { placement: b }: SceneBody) =>
    Math.hypot(a.x - b.x, a.y - b.y);
  const sizes = ctx.bodies.map((body, i) => {
    const { reach, own, clear } = drawn[i];
    const grown = reach - own;
    if (grown <= 0) return reach;
    let share = 1;
    ctx.bodies.forEach((other, j) => {
      if (i === j) return;
      const room = apart(body, other) - clear - drawn[j].clear - GAP_PX / scale;
      share = Math.min(share, Math.max(room, 0) / (grown + drawn[j].reach - drawn[j].own));
    });
    return own + grown * share;
  });
  return ctx.bodies.map((body, i) => {
    let room = Infinity;
    ctx.bodies.forEach((other, j) => {
      if (i !== j) room = Math.min(room, apart(body, other) - sizes[i] - sizes[j]);
    });
    const floorPx = BODY_FLOOR_PX * Math.min(1, sizes[i] / least);
    const hazePx = Math.min(HAZE_FLOOR_PX, Math.max(0, room * scale - GAP_PX) / 2);
    return { ...body, look: { ...body.look, floorPx, hazePx } };
  });
}

/**
 * `ctx` as its picture of `width` by `height` shows it, and the camera scale that brings what it
 * draws to the edges: the bodies in true proportion, without the dashed border far outside them.
 */
export function framed(
  ctx: SystemContext,
  width: number,
  height: number,
): { ctx: SystemContext; scale: number } {
  const reach = drawnReach(ctx, fitScale(ctx.viewRadius, width, height));
  const scale = fitScale(reach, width - 2 * EDGE_PX, height - 2 * EDGE_PX);
  const bodies = keptApart(ctx, scale);
  return {
    ctx: {
      ...ctx,
      layout: { ...ctx.layout, innerRadius: 0 },
      bodies,
      bodyById: new Map(bodies.map((body) => [body.placement.id, body])),
    },
    scale,
  };
}
