/**
 * How the fleets of a system share the space on screen: the ones whose icons would overlap fan
 * out side by side, or, past `MOST_FANNED`, stand as one icon for each owner with a count.
 */
import type { FleetSummary } from "../../generated/FleetSummary";
import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../lib/geometry/geometry";
import { fleetsPower } from "../../lib/details/fleets";
import type { Pt } from "../../lib/geometry/pt";
import type { SystemContext } from "./context";
import { drawnDisc, drawnPoint, shownModel } from "./geometry";
import type { SceneStructure } from "./structures/structure";

/** The most fleets a group shows one by one. */
const MOST_FANNED = 4;
/** How far one icon of a fan overlaps the next, in screen pixels. */
const FAN_OVERLAP_PX = 2;
/** The most icons side by side before a fan starts another row. */
const FAN_ACROSS = 5;
/** Between a group and the star or starbase it is moved clear of, in screen pixels. */
const CLEAR_PX = 2;
/** How many zoom steps there are to a doubling: fleets are grouped again once a step. */
const STEPS_PER_DOUBLING = 4;

/**
 * The number beside a count's icon, in screen pixels: how far past the icon it starts, how far
 * above the icon's middle it stands, how tall it is, and the room each digit takes. The power
 * of its fleets stands under it, as far below the middle.
 */
export const COUNT_GAP_PX = 1;
export const COUNT_RISE_PX = 4;
export const COUNT_FONT_PX = 12;
const DIGIT_PX = 7;
export const POWER_DROP_PX = 7;
export const POWER_FONT_PX = 10;
const POWER_DIGIT_PX = 6;
/** How large the game's mark before the power is, and the room it takes. */
export const POWER_ICON_PX = 11;

/** The scale the zoom step holding `scale` starts at, where its fleets overlap the most. */
export function zoomStep(scale: number): number {
  return 2 ** (Math.floor(Math.log2(scale) * STEPS_PER_DOUBLING) / STEPS_PER_DOUBLING);
}

/** How wide the numbers beside `s` are, in screen pixels; 0 for a structure that stands for itself. */
function countWidth(s: SceneStructure): number {
  if (s.members === null) return 0;
  const count = DIGIT_PX * String(s.members.length).length;
  return (
    COUNT_GAP_PX +
    Math.max(count, s.power === null ? 0 : POWER_ICON_PX + POWER_DIGIT_PX * s.power.length)
  );
}

/** Whether the world point `at` is on a number beside `s`, as drawn at camera scale `camScale`. */
export function onCount(s: SceneStructure, camScale: number, at: Pt): boolean {
  if (s.members === null) return false;
  const point = drawnPoint(s, camScale);
  const right = (at.x - point.x) * SAVE_X_SIGN * camScale;
  const down = (at.y - point.y) * SAVE_Y_SIGN * camScale;
  const half = s.iconPx / 2;
  const across = right >= half - COUNT_GAP_PX && right <= half + countWidth(s);
  const onPower = s.power !== null && Math.abs(down - POWER_DROP_PX) <= POWER_FONT_PX / 2;
  return across && (onPower || Math.abs(down + COUNT_RISE_PX) <= COUNT_FONT_PX / 2);
}

/** A circle no fleet covers: a star or a starbase, in save units. */
interface Obstacle extends Pt {
  readonly r: number;
}

/** A box about a point, in save units. */
interface Box extends Pt {
  readonly halfW: number;
  readonly halfH: number;
}

/** Fleets drawn together, as the icons that stand for them about the group's point. */
interface Group extends Box {
  readonly fleets: readonly SceneStructure[];
  readonly marks: readonly SceneStructure[];
}

/** What grouping reads of the fleets: what is known of each, and those spread out of their count. */
interface Known {
  readonly summaries: ReadonlyMap<number, FleetSummary>;
  readonly spread: ReadonlySet<number>;
}

function obstaclesOf(ctx: Pick<SystemContext, "structures" | "bodies">, scale: number): Obstacle[] {
  const stars = ctx.bodies
    .filter((b) => b.placement.star)
    .map(({ placement: { x, y, disc }, look }) => ({ x, y, r: drawnDisc(disc, scale, look) }));
  const starbases = ctx.structures
    .filter((s) => s.kind === "starbase")
    .map((s) => {
      const model = shownModel(s, scale);
      if (model === null) return { x: s.x, y: s.y, r: s.iconPx / 2 / scale };
      const { centre, radius } = model;
      return { x: s.x + SAVE_X_SIGN * centre.x, y: s.y + SAVE_Y_SIGN * centre.y, r: radius };
    });
  return [...stars, ...starbases];
}

function covers(box: Box, o: Obstacle): boolean {
  const dx = Math.max(Math.abs(o.x - box.x) - box.halfW, 0);
  const dy = Math.max(Math.abs(o.y - box.y) - box.halfH, 0);
  return Math.hypot(dx, dy) < o.r;
}

function overlap(a: Box, b: Box): boolean {
  return Math.abs(a.x - b.x) < a.halfW + b.halfW && Math.abs(a.y - b.y) < a.halfH + b.halfH;
}

/**
 * The nearest point to `box`'s where it covers none of `obstacles`: its own, or one to the left
 * or right of an obstacle or above it, as names stand below.
 */
function clearPoint(box: Box, obstacles: readonly Obstacle[], scale: number): Pt {
  const isClear = (at: Pt) => !obstacles.some((o) => covers({ ...box, ...at }, o));
  if (isClear(box)) return { x: box.x, y: box.y };
  const gap = CLEAR_PX / scale;
  const spots = obstacles
    .flatMap((o) => [
      { x: o.x - o.r - box.halfW - gap, y: box.y },
      { x: o.x + o.r + box.halfW + gap, y: box.y },
      { x: box.x, y: o.y - SAVE_Y_SIGN * (o.r + box.halfH + gap) },
    ])
    .filter(isClear);
  const far = (at: Pt) => Math.hypot(at.x - box.x, at.y - box.y);
  return spots.reduce((best, at) => (far(at) < far(best) ? at : best));
}

/**
 * The icons that stand for `fleets`: each its own, or past `MOST_FANNED` one for each owner. An
 * owner's fleets keep their own icons while any of them is spread out.
 */
function marksOf(
  fleets: readonly SceneStructure[],
  { summaries, spread }: Known,
): SceneStructure[] {
  if (fleets.length <= MOST_FANNED) return [...fleets];
  const boss = (s: SceneStructure) => summaries.get(s.id)?.boss === true;
  const power = (s: SceneStructure) => summaries.get(s.id)?.military_power ?? 0;
  const owners = new Map<number | null, SceneStructure[]>();
  for (const fleet of fleets.filter((s) => !boss(s))) {
    const owner = summaries.get(fleet.id)?.owner ?? null;
    owners.set(owner, [...(owners.get(owner) ?? []), fleet]);
  }
  const counts = [...owners.values()].flatMap((held): SceneStructure[] => {
    if (held.length === 1 || held.some((s) => spread.has(s.id))) return held;
    const strongest = held.reduce((best, s) => (power(s) > power(best) ? s : best));
    return [
      {
        ...strongest,
        kind: "fleet_group",
        id: held[0].id,
        members: held.map((s) => s.id),
        power: fleetsPower(held.flatMap((s) => summaries.get(s.id) ?? [])),
        heading: null,
      },
    ];
  });
  return [...fleets.filter(boss), ...counts];
}

/** `fleets` as one group about their middle, moved clear of `obstacles`. */
function groupOf(
  fleets: readonly SceneStructure[],
  known: Known,
  obstacles: readonly Obstacle[],
  scale: number,
): Group {
  const marks = marksOf(fleets, known);
  const cells = marks.map((s) => ({
    w: s.iconPx - FAN_OVERLAP_PX + countWidth(s),
    h: s.iconPx - FAN_OVERLAP_PX,
  }));
  const rows: { start: number; end: number; w: number; h: number }[] = [];
  for (let start = 0; start < cells.length; start += FAN_ACROSS) {
    const row = cells.slice(start, start + FAN_ACROSS);
    const w = row.reduce((sum, cell) => sum + cell.w, 0);
    rows.push({ start, end: start + row.length, w, h: Math.max(...row.map((cell) => cell.h)) });
  }
  const w = Math.max(...rows.map((row) => row.w));
  const h = rows.reduce((sum, row) => sum + row.h, 0);
  const middle = (axis: "x" | "y") => fleets.reduce((sum, s) => sum + s[axis], 0) / fleets.length;
  const box = {
    x: middle("x"),
    y: middle("y"),
    halfW: w / 2 / scale,
    halfH: h / 2 / scale,
  };
  const { x, y } = clearPoint(box, obstacles, scale);
  const placed: SceneStructure[] = [];
  let top = -h / 2;
  for (const row of rows) {
    let left = -row.w / 2;
    for (let i = row.start; i < row.end; i++) {
      const { iconPx } = marks[i];
      const fan = { x: left + (iconPx - FAN_OVERLAP_PX) / 2, y: top + row.h / 2 };
      placed.push({ ...marks[i], x, y, fan });
      left += cells[i].w;
    }
    top += row.h;
  }
  return { ...box, x, y, fleets, marks: placed };
}

/** Groups fleets until no two groups overlap, where each group stands clear of `obstacles`. */
function groupsOf(
  fleets: readonly SceneStructure[],
  known: Known,
  obstacles: readonly Obstacle[],
  scale: number,
): Group[] {
  const groups = fleets.map((s) => groupOf([s], known, obstacles, scale));
  let i = 0;
  while (i < groups.length) {
    const j = groups.findIndex((other, k) => k > i && overlap(groups[i], other));
    if (j < 0) {
      i++;
      continue;
    }
    const [other] = groups.splice(j, 1);
    const both = [...groups[i].fleets, ...other.fleets].sort((a, b) => a.id - b.id);
    groups[i] = groupOf(both, known, obstacles, scale);
    i = 0;
  }
  return groups;
}

function samePoint(a: Pt | null, b: Pt | null): boolean {
  return a === b || (a !== null && b !== null && a.x === b.x && a.y === b.y);
}

/** Whether `a` and `b` draw one fleet, or one count, alike; any other structure is itself alone. */
function sameMark(a: SceneStructure, b: SceneStructure): boolean {
  return (
    a === b ||
    ((a.kind === "fleet" || a.kind === "fleet_group") &&
      a.kind === b.kind &&
      a.id === b.id &&
      a.art === b.art &&
      a.swatch === b.swatch &&
      a.iconPx === b.iconPx &&
      a.plate === b.plate &&
      a.power === b.power &&
      samePoint(a, b) &&
      samePoint(a.fan, b.fan) &&
      samePoint(a.heading, b.heading) &&
      a.members?.join() === b.members?.join())
  );
}

/**
 * `ctx`'s structures with its fleets grouped as they are drawn at camera scale `scale`, clear of
 * its stars and starbases, and one being dragged on its own at its point. The groups hold through
 * the zoom step the scale is in, and the answer is `last` again where it draws the same.
 */
export function groupFleets(
  ctx: Pick<SystemContext, "structures" | "bodies" | "details" | "drag" | "spreadFleets">,
  scale: number,
  last: readonly SceneStructure[] = ctx.structures,
): readonly SceneStructure[] {
  const fleets = ctx.structures.filter((s) => s.kind === "fleet");
  if (fleets.length === 0 || scale <= 0) return ctx.structures;
  const step = zoomStep(scale);
  const known: Known = {
    summaries: new Map(ctx.details?.fleets_present.map((f) => [f.id, f])),
    spread: new Set(ctx.spreadFleets),
  };
  const isHeld = (s: SceneStructure) => s.id === ctx.drag?.fleet;
  const parked = fleets.filter((s) => !isHeld(s));
  const groups = groupsOf(parked, known, obstaclesOf(ctx, step), step);
  const next = [
    ...ctx.structures.filter((s) => s.kind !== "fleet"),
    ...groups.flatMap((group) => group.marks),
    ...fleets.filter(isHeld),
  ];
  const same = next.length === last.length && next.every((s, i) => sameMark(s, last[i]));
  return same ? last : next;
}
