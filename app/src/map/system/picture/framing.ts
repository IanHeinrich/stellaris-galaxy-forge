import type { Bounds } from "../../../generated/Bounds";
import { WORMHOLE_RADIUS } from "../../../lib/details/discs";
import type { Pt } from "../../../lib/geometry/pt";
import type { SceneBody } from "../bodies";
import { fitScale } from "../camera";
import type { SystemContext } from "../context";
import {
  BODY_FLOOR_PX,
  HAZE_FLOOR_PX,
  SELECTED_GAP_PX,
  SELECTED_WIDTH_PX,
  drawnDisc,
  drawnHaze,
  drawnPoint,
  drawnRings,
  leastDisc,
  shownModel,
} from "../geometry";
import { lightReach } from "../layers/starLight";

/** What is kept clear round the system in its picture, in pixels. */
export const EDGE_PX = 6;
/** What is kept clear between two bodies that would touch at the least size the system view draws, in pixels. */
const GAP_PX = 2;

/** How far the ring round the marked body reaches past its disc, in pixels. */
const MARK_PX = SELECTED_GAP_PX + SELECTED_WIDTH_PX / 2;

/**
 * The smallest a disc radius is drawn in the picture of a whole system, as `BODY_FLOOR_PX` is for the
 * system view: a whole system is so small there that its bodies would be specks.
 */
const LEAST_PX = { star: 7, planet: 6, moon: 4 } as const;

/** `ctx` with each of its bodies large enough to make out in a picture of the whole system. */
export function readable(ctx: SystemContext): SystemContext {
  const bodies = ctx.bodies.map((body): SceneBody => {
    const { star, moon } = body.placement;
    const floorPx = LEAST_PX[star ? "star" : moon ? "moon" : "planet"];
    return { ...body, look: { ...body.look, floorPx } };
  });
  return { ...ctx, bodies, bodyById: new Map(bodies.map((body) => [body.placement.id, body])) };
}

/** A round thing drawn, in save units. */
interface Drawn {
  x: number;
  y: number;
  radius: number;
}

/** The box round everything drawn, in save units. */
interface Box {
  across: Bounds;
  down: Bounds;
}

/**
 * The box round everything of `ctx` drawn at camera scale `scale`. A model larger than the system,
 * such as a cloud round it, counts no further than the system view fits. A star counts to the end
 * of its light, so none is cut off, and the body the picture marks to the end of its ring.
 */
function drawnBox(ctx: SystemContext, scale: number): Box {
  const marked = ctx.drag?.body ?? null;
  const drawn: Drawn[] = [
    ...ctx.bodies.map(({ placement: { x, y, disc }, look }) => ({
      x,
      y,
      radius: drawnDisc(disc, scale, look),
    })),
    ...drawnRings(ctx.layout, 1 / scale).map(({ cx: x, cy: y, radius }) => ({ x, y, radius })),
    ...ctx.belts.map(({ outer: radius }) => ({ x: 0, y: 0, radius })),
    ...ctx.wormholes.map(({ x, y }) => ({ x, y, radius: WORMHOLE_RADIUS })),
    ...ctx.structures.map((structure) => ({
      ...drawnPoint(structure, scale),
      radius: shownModel(structure, scale)?.radius ?? 0,
    })),
  ];
  // Past the system's edge too, as a moon's picture ends at the moon farthest out.
  const unbounded: Drawn[] = [
    ...ctx.bodies
      .filter(({ placement }) => placement.star)
      .map(({ placement: { x, y, disc }, look }) => ({
        x,
        y,
        radius: lightReach(look.flare, look.blackHole) * drawnDisc(disc, scale, look),
      })),
    ...ctx.bodies
      .filter(({ placement }) => placement.id === marked)
      .map(({ placement: { x, y, disc }, look }) => ({
        x,
        y,
        radius: drawnDisc(disc, scale, look) + MARK_PX / scale,
      })),
  ];
  const whole = { x: 0, y: 0, radius: ctx.viewRadius };
  const ends = (discs: readonly Drawn[], at: "x" | "y", most: number): Bounds => ({
    min: Math.max(-most, Math.min(...discs.map((disc) => disc[at] - disc.radius))),
    max: Math.min(most, Math.max(...discs.map((disc) => disc[at] + disc.radius))),
  });
  const span = (at: "x" | "y"): Bounds => {
    const things = ends(drawn.length > 0 ? drawn : [whole], at, ctx.viewRadius);
    const light = ends(unbounded, at, Infinity);
    return { min: Math.min(things.min, light.min), max: Math.max(things.max, light.max) };
  };
  return { across: span("x"), down: span("y") };
}

/**
 * The bodies of `ctx` as a picture at camera scale `scale` draws them: at the system view's sizes,
 * but the least size of each, and of its haze, no larger than leaves a gap between it and any body
 * it stands clear of.
 */
function keptApart(ctx: SystemContext, scale: number): SceneBody[] {
  const drawn = ctx.bodies.map(({ placement, look, atmosphere }) => {
    const { floorPx = BODY_FLOOR_PX } = look;
    const least = leastDisc(scale, floorPx);
    const reach = drawnDisc(placement.disc, scale, look);
    const own = reach > least ? reach : Math.min(placement.disc, reach);
    // As its class's haze stands to its disc, with no least width.
    const haze = drawnHaze({ atmosphere, look: { ...look, hazePx: 0 } }, own, scale);
    return { reach, own, clear: own + haze, floorPx, least };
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
    const floorPx = drawn[i].floorPx * Math.min(1, sizes[i] / drawn[i].least);
    const hazePx = Math.min(HAZE_FLOOR_PX, Math.max(0, room * scale - GAP_PX) / 2);
    return { ...body, look: { ...body.look, floorPx, hazePx } };
  });
}

const middle = ({ min, max }: Bounds) => (min + max) / 2;
const length = ({ min, max }: Bounds) => Math.max(max - min, 2);

/**
 * `ctx` as its picture of `width` by `height` shows it, with the camera that brings what it draws
 * to the edges, the point it looks at and its scale: the bodies in true proportion, without the
 * dashed border far outside them.
 */
export function framed(
  ctx: SystemContext,
  width: number,
  height: number,
): { ctx: SystemContext; centre: Pt; scale: number } {
  const fit = (box: Box) =>
    Math.min((width - 2 * EDGE_PX) / length(box.across), (height - 2 * EDGE_PX) / length(box.down));
  // What is drawn a number of pixels across is measured again at the scale the first box gives.
  const { across, down } = drawnBox(
    ctx,
    fit(drawnBox(ctx, fitScale(ctx.viewRadius, width, height))),
  );
  const scale = fit({ across, down });
  const bodies = keptApart(ctx, scale);
  return {
    ctx: {
      ...ctx,
      layout: { ...ctx.layout, innerRadius: 0 },
      bodies,
      bodyById: new Map(bodies.map((body) => [body.placement.id, body])),
    },
    centre: { x: middle(across), y: middle(down) },
    scale,
  };
}
