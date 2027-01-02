import type { Nebula } from "../../generated/Nebula";
import type { SystemNode } from "../../generated/SystemNode";
import type { LaneRef } from "../../store/editorStore";
import { unlinkedTo } from "../../store/galaxyStore";
import { distToSegmentSq } from "../../lib/geometry/geometry";
import { dist2, type Pt } from "../../lib/geometry/pt";
import type { Segment } from "../../lib/geometry/segments";
import type { Camera } from "../Camera";
import type { LaneSource, LaneTarget } from "../interaction/MapIntent";
import { linkRefusal } from "../../lib/scenario/feLinks";
import { FE_ZONE_RADIUS, feZoneCentre } from "../../lib/scenario/feZone";
import type { MapEdge } from "./edges";
import { laneRef, type PickIndex } from "./pickIndex";
import {
  LANE_PICK_RADIUS_PX,
  MIDPOINT_HIT_PX,
  NEBULA_CENTRE_HIT_PX,
  NEBULA_HANDLE_HIT_PX,
  NEBULA_RING_HIT_PX,
  ringZoneOf,
  ROTATE_HIT_PX,
  SNAP_RADIUS_PX,
  systemReachPx,
  zoneOf,
  type Zone,
} from "./zones";
import { portCapable as portsAt } from "../../lib/visual/labels";
import { markerScale } from "../layers/MapLayer";
import type { Systems } from "../RenderContext";
import type { SpatialGrid } from "../../lib/spatialGrid";
import type { RotateGizmo } from "../rotateGizmo";

/** So a near-zero nebula or zone stays grabbable. */
const CENTRE_MIN_HIT_PX = 4;

/** How far from its centre a disc of world `radius` is grabbed by the centre, in screen pixels. */
function centreReachPx(radius: number, scale: number): number {
  return Math.max(CENTRE_MIN_HIT_PX, Math.min(NEBULA_CENTRE_HIT_PX, (radius * scale) / 2));
}

export interface SystemPick {
  system: number | null;
  /** Where on the system the point landed, or `null` when it landed on none. */
  zone: Zone | null;
}

export interface EdgePick {
  edge: MapEdge | null;
  /** Whether the point is on the hovered edge's midpoint button. */
  midpointHit: boolean;
}

/** Where on a nebula a point landed: its centre marker, a resize handle, or its ring band. */
export type NebulaPart = "centre" | "handle" | "ring";

export interface NebulaPick {
  index: number;
  part: NebulaPart;
  /** Which axis a handle lies on: `x` for the east and west handles, `y` for north and south. */
  axis?: "x" | "y";
}

/** The four cardinal points of a nebula's ring, where its resize handles sit: +x, -x, +y, -y. */
export function nebulaHandles(n: Nebula): Pt[] {
  return [
    { x: n.x + n.radius, y: n.y },
    { x: n.x - n.radius, y: n.y },
    { x: n.x, y: n.y + n.radius },
    { x: n.x, y: n.y - n.radius },
  ];
}

const PART_RANK: Record<NebulaPart, number> = { centre: 0, handle: 1, ring: 2 };

/**
 * The nebula a world point grabs, and where. Inside the disc is not a hit, so a click there
 * still clears the selection or starts a marquee; handles only answer while `selected` is theirs.
 * A cloud drawn smaller than the centre marker keeps half its radius for the ring.
 */
export function pickNebula(
  nebulae: readonly Nebula[],
  cam: Camera,
  at: Pt,
  selected: number | null,
): NebulaPick | null {
  let best: NebulaPick | null = null;
  let bestRank = Infinity;
  let bestDist = Infinity;
  nebulae.forEach((n, index) => {
    const hit = hitOn(n, cam, at, index === selected);
    if (!hit) return;
    const rank = PART_RANK[hit.part];
    if (rank > bestRank || (rank === bestRank && hit.dist >= bestDist)) return;
    best = hit.axis ? { index, part: hit.part, axis: hit.axis } : { index, part: hit.part };
    bestRank = rank;
    bestDist = hit.dist;
  });
  return best;
}

/** The closest part of one nebula the point is on, with its distance in screen pixels. */
function hitOn(
  n: Nebula,
  cam: Camera,
  at: Pt,
  selected: boolean,
): { part: NebulaPart; dist: number; axis?: "x" | "y" } | null {
  const toCentre = Math.hypot(n.x - at.x, n.y - at.y);
  const centrePx = toCentre * cam.scale;
  if (centrePx <= centreReachPx(n.radius, cam.scale)) {
    return { part: "centre", dist: centrePx };
  }
  if (selected) {
    let handlePx = Infinity;
    let axis: "x" | "y" = "x";
    nebulaHandles(n).forEach((h, i) => {
      const px = Math.hypot(h.x - at.x, h.y - at.y) * cam.scale;
      if (px < handlePx) {
        handlePx = px;
        axis = i < 2 ? "x" : "y";
      }
    });
    if (handlePx <= NEBULA_HANDLE_HIT_PX) return { part: "handle", dist: handlePx, axis };
  }
  const ringPx = Math.abs(toCentre - n.radius) * cam.scale;
  return ringPx <= NEBULA_RING_HIT_PX ? { part: "ring", dist: ringPx } : null;
}

/** Where on a multi-selection's gizmo a point landed: the pivot it turns about, or the rotate handle. */
export type RotatePart = "pivot" | "handle";

export interface RotatePick {
  part: RotatePart;
  /** The pivot the selection turns about, in world-container units. */
  pivot: Pt;
}

/** The part of `gizmo` within reach of the screen point (sx, sy), the nearer where both are. */
export function pickRotate(
  gizmo: RotateGizmo | null,
  cam: Camera,
  sx: number,
  sy: number,
): RotatePick | null {
  if (!gizmo) return null;
  const px = (p: Pt) => {
    const s = cam.worldToScreen(p.x, p.y);
    return Math.hypot(s.x - sx, s.y - sy);
  };
  const handle = px(gizmo.handle);
  const pivot = px(gizmo.pivot);
  if (Math.min(handle, pivot) > ROTATE_HIT_PX) return null;
  return { part: handle <= pivot ? "handle" : "pivot", pivot: gizmo.pivot };
}

/** A fallen empire zone under the pointer, named by the system that anchors it, and where on it. */
export interface FeZonePick {
  anchor: number;
  /** On the ring band, or on the port band just outside it. */
  zone: "ring" | "port";
}

/** Which part of a zone wins where a point is on more than one zone: the ring band first. */
const ZONE_RANK = { ring: 0, port: 1, centre: 2 } as const;

/**
 * The zone whose ring band, port band or centre a world point is on, a ring band winning over a
 * port band, either over a centre, and the nearer ring where two overlap. A centre reads as the
 * ring, so pressing there moves the zone; the rest of the inside is empty space, where a click
 * clears the selection or starts a marquee as it would anywhere else.
 */
export function pickFeZone(index: PickIndex, cam: Camera, at: Pt): FeZonePick | null {
  const k = markerScale(cam.scale);
  let best: FeZonePick | null = null;
  let bestRank = Infinity;
  let bestPx = Infinity;
  for (const s of index.anchors()) {
    const offset = ringOffset(s, at);
    if (offset === null) continue;
    const px = Math.abs(offset) * cam.scale;
    const ring = ringZoneOf(offset * cam.scale, k);
    const rank = ring ? ZONE_RANK[ring] : centreHit(offset, cam) ? ZONE_RANK.centre : null;
    if (rank === null) continue;
    if (rank > bestRank || (rank === bestRank && px >= bestPx)) continue;
    best = { anchor: s.id, zone: ring ?? "ring" };
    bestRank = rank;
    bestPx = px;
  }
  return best;
}

/** Whether a point `offset` outside the ring (negative inside) is within the zone's centre handle. */
function centreHit(offset: number, cam: Camera): boolean {
  return (offset + FE_ZONE_RADIUS) * cam.scale <= centreReachPx(FE_ZONE_RADIUS, cam.scale);
}

/** How far a world point lies outside the ring `anchor` anchors, negative inside; null without a zone. */
function ringOffset(anchor: SystemNode, at: Pt): number | null {
  if (anchor.fe_zone === null) return null;
  const c = feZoneCentre(anchor, anchor.fe_zone);
  return Math.hypot(c.x - at.x, c.y - at.y) - FE_ZONE_RADIUS;
}

/** How far from a system's star a point still picks it, in world units. */
export function systemReach(camScale: number): number {
  return systemReachPx(markerScale(camScale), portsAt(camScale)) / camScale;
}

/** The system under a world point, and whether the point is on its star or its port band. */
export function pickSystem(grid: SpatialGrid, cam: Camera, at: Pt): SystemPick {
  const k = markerScale(cam.scale);
  const portCapable = portsAt(cam.scale);
  const s = grid.nearestSystem(at.x, at.y, systemReach(cam.scale));
  if (!s) return { system: null, zone: null };
  const zone = zoneOf(Math.hypot(s.x - at.x, s.y - at.y) * cam.scale, k, portCapable);
  return zone ? { system: s.id, zone } : { system: null, zone: null };
}

/**
 * The edge under a point in the index's space, a lane before a zone's link and links only while
 * `links`; `sticky` keeps the hovered edge while the point is on its button.
 */
export function pickEdge(
  index: PickIndex,
  cam: Camera,
  at: Pt,
  sticky: MapEdge | null,
  links: boolean,
): EdgePick {
  if (sticky && nearMidpoint(cam, index.segment(sticky), at)) {
    return { edge: sticky, midpointHit: true };
  }
  const edge = index.nearestEdge(at.x, at.y, LANE_PICK_RADIUS_PX / cam.scale, links);
  return { edge, midpointHit: edge !== null && nearMidpoint(cam, index.segment(edge), at) };
}

/**
 * The pair the scenario keeps from a lane whose dash lies under a point, the nearest where two
 * do, with each system where `place` puts it. Only a right-click asks, so it scans every pair
 * rather than keep an index of them.
 */
export function pickPrevented(
  systems: Systems,
  cam: Camera,
  at: Pt,
  place: (s: SystemNode) => Pt = (s) => s,
): LaneRef | null {
  let best: LaneRef | null = null;
  let bestD2 = (LANE_PICK_RADIUS_PX / cam.scale) ** 2;
  for (const s of systems.values()) {
    for (const to of s.prevented) {
      const b = systems.get(to);
      if (!b) continue;
      const p = place(s);
      const q = place(b);
      const d2 = distToSegmentSq(at.x, at.y, p.x, p.y, q.x, q.y);
      if (d2 < bestD2) {
        bestD2 = d2;
        best = laneRef(s.id, to);
      }
    }
  }
  return best;
}

/** Whether a world point is within the midpoint button of a segment. */
function nearMidpoint(cam: Camera, segment: Segment | null, at: Pt): boolean {
  if (!segment) return false;
  const { a, b } = segment;
  const d = Math.hypot((a.x + b.x) / 2 - at.x, (a.y + b.y) / 2 - at.y);
  return d * cam.scale <= MIDPOINT_HIT_PX;
}

const NO_NAME = () => "";
const NO_IDS: ReadonlySet<number> = new Set();
const idSets = new WeakMap<readonly number[], ReadonlySet<number>>();

/** `ids` as a set, made once per array: a lane drag hands the same group to every move. */
function idSet(ids: readonly number[]): ReadonlySet<number> {
  let set = idSets.get(ids);
  if (!set) {
    set = new Set(ids);
    idSets.set(ids, set);
  }
  return set;
}

/** The pointer of a lane drag from `from`, and what `snapTarget` snaps it to. */
export interface SnapQuery {
  grid: SpatialGrid;
  index: PickIndex;
  systems: Systems;
  cam: Camera;
  /** The pointer in the grid's space. */
  at: Pt;
  /** The same point on the plane. */
  plane: Pt;
  from: LaneSource;
  /** Whether the zones show. */
  zones: boolean;
}

/**
 * What a lane drag would snap to: the nearest system of `grid` inside the snap radius of `at`,
 * or, for a drag from systems while zones show, the zone whose ring line passes near `plane`;
 * and whether the lane or link could be added.
 */
export function snapTarget({
  grid,
  index,
  systems,
  cam,
  at,
  plane,
  from,
  zones,
}: SnapQuery): LaneTarget | null {
  const reach = SNAP_RADIUS_PX / cam.scale;
  const near = nearestOutside(grid, at, reach, from.kind === "systems" ? idSet(from.ids) : NO_IDS);
  const s = near && systems.get(near.id);
  if (s) return { kind: "system", id: s.id, valid: canConnect(systems, from, s) };
  if (from.kind !== "systems" || !zones) return null;
  const anchor = nearestRing(index, plane, reach);
  if (!anchor) return null;
  const valid = from.ids.some((id) => {
    const system = systems.get(id);
    return system !== undefined && linkRefusal(anchor, system, NO_NAME) === null;
  });
  return { kind: "feZone", anchor: anchor.id, valid };
}

/** Whether a drag from `from` dropped on `target` adds a lane, or a link from a zone's port. */
function canConnect(systems: Systems, from: LaneSource, target: SystemNode): boolean {
  if (from.kind === "systems") return unlinkedTo(systems, target.id, from.ids).length > 0;
  const anchor = systems.get(from.anchor);
  return anchor !== undefined && linkRefusal(anchor, target, NO_NAME) === null;
}

/** The anchor whose ring line lies within `maxDist` of a world point, the nearest where two do. */
function nearestRing(index: PickIndex, at: Pt, maxDist: number): SystemNode | null {
  let best: SystemNode | null = null;
  let bestOffset = maxDist;
  for (const s of index.anchors()) {
    const offset = ringOffset(s, at);
    if (offset !== null && Math.abs(offset) <= bestOffset) {
      bestOffset = Math.abs(offset);
      best = s;
    }
  }
  return best;
}

/** The closest system to a world point within `maxDist`, skipping `excluded`. */
function nearestOutside(
  grid: SpatialGrid,
  at: Pt,
  maxDist: number,
  excluded: ReadonlySet<number>,
): SystemNode | null {
  let best: SystemNode | null = null;
  let bestD2 = Infinity;
  grid.forEachWithin(at.x, at.y, maxDist, (s) => {
    if (excluded.has(s.id)) return;
    const d2 = dist2(s, at);
    if (d2 <= bestD2) {
      bestD2 = d2;
      best = s;
    }
  });
  return best;
}
