import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../lib/geometry/geometry";
import type { Pt } from "../../lib/geometry/pt";
import type { Camera } from "../Camera";
import { PICK_RADIUS_PX } from "../picking/zones";
import { sameHandle, type HandleRef } from "./drag";
import type { SceneBody } from "./bodies";
import type { SceneHandle } from "./handles";
import type { SceneWormhole } from "./wormholes";
import type { Exit, SystemContext } from "./context";
import type { SceneStructure, StructureKind } from "./structures/structure";
import { onCount } from "./fleetGroups";
import { drawnDisc, drawnPoint, drawnWormhole, exitCentre, shownModel } from "./geometry";

const centre: Pt = { x: 0, y: 0 };

/** What a target with an id names: a body, a wormhole, a hyperlane arrow or a structure. */
export type IdKind = "body" | "wormhole" | "exit" | StructureKind;

/**
 * What the pointer can rest on in the scene: a body, a wormhole, a hyperlane arrow, a
 * megastructure, a starbase, an ambient object, a fleet, a count of fleets or a handle.
 */
export type SceneTarget =
  | { readonly kind: IdKind; readonly id: number }
  | { readonly kind: "handle"; readonly ref: HandleRef };

export function sameTarget(a: SceneTarget | null, b: SceneTarget | null): boolean {
  if (a === null || b === null) return a === b;
  if (a.kind === "handle") return b.kind === "handle" && sameHandle(a.ref, b.ref);
  return b.kind !== "handle" && a.kind === b.kind && a.id === b.id;
}

/** The body, wormhole, arrow or structure `target` names, as `kind`; null for anything else. */
export function idOf(target: SceneTarget | null, kind: IdKind): number | null {
  return target !== null && target.kind !== "handle" && target.kind === kind ? target.id : null;
}

/** The handle `target` names, or null. */
export function handleOf(target: SceneTarget | null): HandleRef | null {
  return target?.kind === "handle" ? target.ref : null;
}

/**
 * The body nearest the world point `at` within its drawn disc or the pick radius, whichever is
 * larger; a star drawn from the galaxy's record while the system loads is never picked.
 */
export function pickBody(bodies: readonly SceneBody[], cam: Camera, at: Pt): number | null {
  let best: number | null = null;
  let bestPx = Infinity;
  for (const body of bodies) {
    if (body.planet === null) continue;
    const { x, y, disc } = body.placement;
    const px = Math.hypot(x - at.x, y - at.y) * cam.scale;
    const reach = Math.max(PICK_RADIUS_PX, drawnDisc(disc, cam.scale, body.look) * cam.scale);
    if (px <= reach && px < bestPx) {
      best = body.placement.id;
      bestPx = px;
    }
  }
  return best;
}

/**
 * The wormhole nearest the world point `at` within its drawn vortex or the pick radius, whichever
 * is larger.
 */
export function pickWormhole(
  wormholes: readonly SceneWormhole[],
  cam: Camera,
  at: Pt,
): number | null {
  let best: number | null = null;
  let bestPx = Math.max(PICK_RADIUS_PX, drawnWormhole(cam.scale) * cam.scale);
  for (const { id, x, y } of wormholes) {
    const px = Math.hypot(x - at.x, y - at.y) * cam.scale;
    if (px <= bestPx) {
      best = id;
      bestPx = px;
    }
  }
  return best;
}

/** The neighbour whose hyperlane arrow is nearest the world point `at`, within the pick radius. */
export function pickExit(exits: readonly Exit[], cam: Camera, at: Pt): number | null {
  let best: number | null = null;
  let bestPx = PICK_RADIUS_PX;
  for (const exit of exits) {
    const c = exitCentre(exit, cam.scale, centre);
    const px = Math.hypot(c.x - at.x, c.y - at.y) * cam.scale;
    if (px <= bestPx) {
      best = exit.neighbour;
      bestPx = px;
    }
  }
  return best;
}

/**
 * Whether the world point `at` falls in the ellipse inscribed in `s`'s landed model sprite, so
 * the empty corners round a round model leave what is under them pickable.
 */
function onModel(s: SceneStructure, at: Pt, cam: Camera): boolean {
  const model = shownModel(s, cam.scale);
  if (model === null) return false;
  const { width, height, centre } = model;
  const right = (at.x - s.x) * SAVE_X_SIGN;
  const down = (at.y - s.y) * SAVE_Y_SIGN;
  const across = (right - centre.x) / (width / 2);
  const along = (down - centre.y) / (height / 2);
  return across * across + along * along <= 1;
}

/** Whether a click can pick `s`: anything but a stand-in for a structure the game places at random. */
function pickable(s: SceneStructure): boolean {
  return !s.chance.random;
}

/** The megastructure or starbase whose landed model sprite covers the world point `at`; the nearest point wins. */
function structureOnModel(
  structures: readonly SceneStructure[],
  cam: Camera,
  at: Pt,
): SceneStructure | null {
  let best: SceneStructure | null = null;
  let bestDistance = Infinity;
  for (const s of structures.filter(pickable)) {
    const distance = Math.hypot(s.x - at.x, s.y - at.y);
    if (onModel(s, at, cam) && distance < bestDistance) {
      best = s;
      bestDistance = distance;
    }
  }
  return best;
}

/** How far the world point `at` is from where `s` is drawn, in screen pixels. */
function pxFrom(s: SceneStructure, cam: Camera, at: Pt): number {
  const point = drawnPoint(s, cam.scale);
  return Math.hypot(point.x - at.x, point.y - at.y) * cam.scale;
}

/** A structure under the pointer, and how far its middle is from it, in screen pixels. */
interface Near {
  readonly target: { readonly kind: StructureKind; readonly id: number };
  readonly px: number;
}

const isFleet = (s: SceneStructure): boolean => s.kind === "fleet" || s.kind === "fleet_group";

/**
 * The fleet, or the count of several, whose drawn icon or number the world point `at` is on: the
 * nearest, or the one drawn last of a tie.
 */
function pickFleet(structures: readonly SceneStructure[], cam: Camera, at: Pt): Near | null {
  let best: Near | null = null;
  for (const s of structures) {
    if (!isFleet(s)) continue;
    const px = pxFrom(s, cam, at);
    const on = px <= s.iconPx / 2 || onCount(s, cam.scale, at);
    if (on && px <= (best?.px ?? Infinity)) best = { target: { kind: s.kind, id: s.id }, px };
  }
  return best;
}

/** Whether the world point `at` is on the drawn disc of `body`, the floor left out. */
function onDisc(bodies: readonly SceneBody[], body: number | null, cam: Camera, at: Pt): boolean {
  const found = body === null ? undefined : bodies.find((b) => b.placement.id === body);
  if (found === undefined || found.planet === null) return false;
  const { x, y, disc } = found.placement;
  return Math.hypot(x - at.x, y - at.y) <= drawnDisc(disc, cam.scale, found.look);
}

/**
 * The structure whose model covers the world point `at`, or whose point is within the pick radius
 * of it; the nearest point wins.
 */
function nearestStructure(structures: readonly SceneStructure[], cam: Camera, at: Pt): Near | null {
  let best: Near | null = null;
  for (const s of structures.filter(pickable)) {
    const px = pxFrom(s, cam, at);
    if ((px <= PICK_RADIUS_PX || onModel(s, at, cam)) && px < (best?.px ?? Infinity)) {
      best = { target: { kind: s.kind, id: s.id }, px };
    }
  }
  return best;
}

/**
 * The belt whose drawn band the world point `at` is over, or the inner radius it is near, within the
 * pick radius on screen: the one whose handles show. Only what has handles counts, and inside two
 * bands the nearer circle wins.
 */
export function handleOwnerAt(
  ctx: Pick<SystemContext, "handles" | "belts">,
  cam: Camera,
  at: Pt,
): HandleRef | null {
  const dist = Math.hypot(at.x, at.y);
  let best: HandleRef | null = null;
  let bestOff = Infinity;
  let seen: HandleRef | null = null;
  for (const { ref, radius } of ctx.handles) {
    if (sameHandle(ref, seen)) continue;
    seen = ref;
    const belt = ref.kind === "belt" ? ctx.belts[ref.index] : undefined;
    const half = belt ? (belt.outer - belt.inner) / 2 : 0;
    const off = Math.abs(dist - radius);
    if ((off - half) * cam.scale > PICK_RADIUS_PX || off >= bestOff) continue;
    best = ref;
    bestOff = off;
  }
  return best;
}

/** `shown`, where one of its handles is within the pick radius of the world point `at`; a hidden handle never. */
export function pickHandle(
  handles: readonly SceneHandle[],
  cam: Camera,
  at: Pt,
  shown: HandleRef | null,
): HandleRef | null {
  const near = handles.some(
    (h) =>
      sameHandle(h.ref, shown) && Math.hypot(h.x - at.x, h.y - at.y) * cam.scale <= PICK_RADIUS_PX,
  );
  return near ? shown : null;
}

/**
 * What the world point `at` is over. A wormhole, one of the `shown` band's handles, a hyperlane
 * arrow and then the plate `plateAt` finds there come first where a fleet's icon or a structure's
 * model covers the point. Next is a count of fleets, whose number stands well off its middle, or a
 * fleet, unless the middle of a body or of another structure is nearer than the fleet's. Next is
 * the disc of the body a covering structure stands on, then that structure, which is drawn over the
 * bodies.
 * Elsewhere: a body's disc, the plate `plateAt` finds, a wormhole, a handle, an arrow, or a
 * structure near its point.
 */
export function pickTarget(
  ctx: Pick<
    SystemContext,
    "bodies" | "bodyById" | "wormholes" | "handles" | "exits" | "structures"
  >,
  cam: Camera,
  at: Pt,
  plateAt: () => SceneTarget | null,
  shown: HandleRef | null,
): SceneTarget | null {
  const others = (): SceneTarget | null => {
    const wormhole = pickWormhole(ctx.wormholes, cam, at);
    if (wormhole !== null) return { kind: "wormhole", id: wormhole };
    const handle = pickHandle(ctx.handles, cam, at, shown);
    if (handle !== null) return { kind: "handle", ref: handle };
    const exit = pickExit(ctx.exits, cam, at);
    return exit === null ? null : { kind: "exit", id: exit };
  };
  const bodyAt = pickBody(ctx.bodies, cam, at);
  const fleet = pickFleet(ctx.structures, cam, at);
  if (fleet !== null) {
    const body = bodyAt === null ? undefined : ctx.bodyById.get(bodyAt)?.placement;
    const bodyPx = body ? Math.hypot(body.x - at.x, body.y - at.y) * cam.scale : Infinity;
    const fixed = ctx.structures.filter((s) => !isFleet(s));
    const fixedPx = nearestStructure(fixed, cam, at)?.px ?? Infinity;
    const yields = fleet.target.kind === "fleet" && Math.min(bodyPx, fixedPx) < fleet.px;
    if (!yields) return others() ?? plateAt() ?? fleet.target;
  }
  const covering = structureOnModel(ctx.structures, cam, at);
  if (covering !== null) {
    const under = onDisc(ctx.bodies, covering.on, cam, at) ? covering.on : null;
    const own: SceneTarget =
      under === null ? { kind: covering.kind, id: covering.id } : { kind: "body", id: under };
    return others() ?? plateAt() ?? own;
  }
  // A disc wins over a plate drawn across it, so a body under another's plate stays pickable.
  if (bodyAt !== null) return { kind: "body", id: bodyAt };
  return plateAt() ?? others() ?? nearestStructure(ctx.structures, cam, at)?.target ?? null;
}

/** A shown plate: its top-left in world units and its size in screen pixels. */
export interface PlateBox {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A shown name plate of the body `id`. */
export interface PlatePick extends PlateBox {
  id: number;
}

/** The first of `plates` that covers the screen point `s`, resource rows included. */
export function plateUnder<T extends PlateBox>(plates: readonly T[], cam: Camera, s: Pt): T | null {
  const top: Pt = { x: 0, y: 0 };
  for (const plate of plates) {
    cam.worldToScreen(plate.x, plate.y, top);
    const inX = s.x >= top.x && s.x < top.x + plate.w;
    if (inX && s.y >= top.y && s.y < top.y + plate.h) return plate;
  }
  return null;
}
