import { type FillStyle, type Graphics, Matrix, type Texture } from "pixi.js";
import type { Region } from "../../lib/geometry/polygon";
import { mixColor } from "../../lib/visual/color";
import { field, once } from "../system/layers/texels";
import { texelTexture } from "../system/layers/textures";

/** Strokes hold their screen width until a pixel spans this many world units, then stop growing. */
const STROKE_MAX_UNIT = 2;
/**
 * The stroke width is snapped to 16 steps a doubling: between steps the bands zoom with the
 * map, and a step of about 4% is too small to see.
 */
const STROKE_STEPS_PER_OCTAVE = 16;
/**
 * Restroking every territory of a late-game galaxy costs about 15 ms of tessellation, so it is
 * spread over frames: about 3000 outline points, some 4 ms, a frame.
 */
const RESTROKE_POINTS_PER_FRAME = 3000;

/** World units per screen pixel for the strokes, capped and snapped. */
export function strokeUnit(camScale: number): number {
  const wanted = Math.min(STROKE_MAX_UNIT, 1 / camScale);
  const step = Math.round(Math.log2(wanted) * STROKE_STEPS_PER_OCTAVE);
  return Math.pow(2, step / STROKE_STEPS_PER_OCTAVE);
}

/** Strokes every ring of `region` on its inside: inside each outer ring, outside each hole. */
export function strokeInside(
  g: Graphics,
  region: Region,
  style: { color: number; width: number; alpha?: number },
): void {
  for (const [outer] of region) g.poly(outer, true);
  g.stroke({ ...style, alignment: 1, join: "round" });
  const holes = region.flatMap((polygon) => polygon.slice(1));
  if (holes.length === 0) return;
  for (const hole of holes) g.poly(hole, true);
  g.stroke({ ...style, alignment: 0, join: "round" });
}

/** How `fillRegion` fills: a colour, or a texture it tints. */
type RegionFill = Pick<FillStyle, "alpha" | "texture" | "matrix" | "textureSpace"> & {
  color: number;
};

/** Which way stripes lean, as the map shows them. */
export type Slant = "rising" | "falling";

const STRIPE_TEXELS = 64;
/** The least width, across the screen, of one stripe and the gap after it. */
const LEAST_STRIPE_PERIOD_PX = 24;

/** One period of rising stripes each way, which repeats without a seam. */
const stripeTexels = once(() =>
  field(STRIPE_TEXELS, STRIPE_TEXELS, (x, y) => (((x + y + 2) / 2) % 1 < 0.5 ? 1 : 0)),
);
let stripeTexture: Texture | null = null;

/**
 * World units across one stripe and its gap at `camScale`. It doubles as the map zooms out, so
 * stripes zoom with the map and stay between 24 and 48 pixels a period.
 */
export function stripePeriod(camScale: number): number {
  return 2 ** Math.ceil(Math.log2(LEAST_STRIPE_PERIOD_PX / camScale));
}

/** Stripes in `color` at 45 degrees, as wide as the gaps between them and fixed to the map. */
export function stripedFill(
  color: number,
  alpha: number,
  period: number,
  slant: Slant,
): RegionFill {
  stripeTexture ??= texelTexture(stripeTexels(), {
    addressMode: "repeat",
    scaleMode: "linear",
    autoGenerateMipmaps: true,
  });
  const scale = period / STRIPE_TEXELS;
  // The texels rise as they are, and the map mirrors x.
  const matrix = new Matrix().scale(slant === "rising" ? -scale : scale, scale);
  return { color, alpha, texture: stripeTexture, matrix, textureSpace: "global" };
}

/** Fills every polygon of `region`, its holes cut out. */
export function fillRegion(g: Graphics, region: Region, style: RegionFill): void {
  for (const [outer, ...holes] of region) {
    g.poly(outer, true).fill(style);
    if (holes.length === 0) continue;
    for (const hole of holes) g.poly(hole, true);
    g.cut();
  }
}

/** `color` at `share` of its saturation, its hue and brightness kept. */
export function desaturate(color: number, share: number): number {
  const value = Math.max((color >> 16) & 0xff, (color >> 8) & 0xff, color & 0xff);
  return mixColor(color, (value << 16) | (value << 8) | value, 1 - share);
}

/** How much of a colour's light, by channel, is left on screen after the game's exposure. */
const MAP_LIGHT = [0.455, 0.495, 0.545];
const GAMMA = 2.2;

/** How far opacity `share` in the light the game blends in reaches on screen. */
export function onScreen(share: number): number {
  return share ** (1 / GAMMA);
}

/**
 * `color` as it looks on the game's galaxy map. The game takes the rgb of its colour file as
 * light, so its gamma step brightens dark colours and greys the vivid ones. `opacity` is how
 * much of the colour covers black space, and `haze` the white light the dust adds.
 */
export function inGameColor(color: number, opacity = 1, haze = 0): number {
  return [16, 8, 0].reduce((out, shift, i) => {
    const light = (MAP_LIGHT[i] * opacity * ((color >> shift) & 0xff)) / 255 + haze;
    return out | (Math.round(255 * onScreen(Math.min(1, light))) << shift);
  }, 0);
}

/** The colour that shows as `target` when painted at `alpha` over `under`. */
export function seenThrough(target: number, alpha: number, under: number): number {
  return [16, 8, 0].reduce((out, shift) => {
    const below = ((under >> shift) & 0xff) * (1 - alpha);
    const channel = Math.round((((target >> shift) & 0xff) - below) / alpha);
    return out | (Math.min(255, Math.max(0, channel)) << shift);
  }, 0);
}

/** A band and its seam, the band's outer part, filled in `color` with the seam darkened. */
export function fillBand(
  g: Graphics,
  { band, seam }: { band: Region; seam: Region },
  style: { color: number; alpha: number; seamDarken: number },
): void {
  fillRegion(g, band, { color: style.color, alpha: style.alpha });
  const darker = mixColor(style.color, 0x000000, style.seamDarken);
  fillRegion(g, seam, { color: darker, alpha: style.alpha });
}

/** The world bounds of every outer ring of `region`: min x, min y, max x, max y. */
export function boundsOf(region: Region): number[] {
  const bounds = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [outer] of region) {
    for (const p of outer) {
      bounds[0] = Math.min(bounds[0], p.x);
      bounds[1] = Math.min(bounds[1], p.y);
      bounds[2] = Math.max(bounds[2], p.x);
      bounds[3] = Math.max(bounds[3], p.y);
    }
  }
  return bounds;
}

/** Every point of every ring of `regions`: what stroking them costs. */
export function pointsOf(...regions: Region[]): number {
  let n = 0;
  for (const region of regions) {
    for (const ring of region.flat()) n += ring.length;
  }
  return n;
}

/** A painted region whose strokes are drawn at a stroke unit and cost its points to redraw. */
export interface Stroked {
  /** The stroke unit it was last drawn at. */
  unit: number;
  /** Its outline's bounds in world units: min x, min y, max x, max y. */
  bounds: number[];
  points: number;
}

/**
 * Redraws the shapes drawn at another unit than `unit`, those inside `view` first, until a
 * frame's budget is spent; whether none is left for the next frame. The cost is counted in
 * outline points, because the strokes are tessellated when the frame renders.
 */
export function restrokeStale<K, T extends Stroked>(
  shapes: ReadonlyMap<K, T>,
  unit: number,
  view: readonly number[],
  redraw: (key: K, shape: T) => void,
): boolean {
  let spent = 0;
  const inView = ({ bounds }: T): boolean =>
    bounds[0] <= view[2] && bounds[2] >= view[0] && bounds[1] <= view[3] && bounds[3] >= view[1];
  const stale = [...shapes].filter(([, shape]) => shape.unit !== unit);
  stale.sort(([, a], [, b]) => Number(inView(b)) - Number(inView(a)));
  for (const [key, shape] of stale) {
    if (spent > 0 && spent + shape.points > RESTROKE_POINTS_PER_FRAME) return false;
    redraw(key, shape);
    spent += shape.points;
  }
  return true;
}
