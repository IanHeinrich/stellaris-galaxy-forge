import type { DocumentKind } from "../generated/DocumentKind";
import type { Guide } from "../generated/Guide";
import type { SystemNode } from "../generated/SystemNode";
import { GALAXY_REACH, L_CLUSTER, LCLUSTER_PREFIX } from "../generated/constants";
import { DOCUMENT_KINDS, type LClusterGuide, type MapEdge } from "./documentKinds";
import type { Pt } from "./geometry/pt";

/** Half the side of the square a scenario's map is drawn to, in world units. */
export const SCENARIO_HALF_EXTENT = 500;

/** The edge a document's systems stay inside: a save's galaxy circle or a scenario's square. */
export type MapExtent = { shape: "circle"; radius: number } | { shape: "square"; half: number };

const SCENARIO_SQUARE: MapExtent = { shape: "square", half: SCENARIO_HALF_EXTENT };

const GALAXY_CIRCLE = (radius: number): MapExtent | null =>
  radius > 0 ? { shape: "circle", radius } : null;

const EXTENTS: Readonly<Record<MapEdge, (radius: number) => MapExtent | null>> = {
  galaxy_radius: GALAXY_CIRCLE,
  scenario_square: () => SCENARIO_SQUARE,
};

/** The extent `edge` bounds for a galaxy of `radius`: null for the galaxy's circle when it records none. */
export function extentOf(edge: MapEdge, radius: number): MapExtent | null {
  return EXTENTS[edge](radius);
}

const REACHES: Readonly<Record<MapEdge, (radius: number) => MapExtent | null>> = {
  galaxy_radius: (radius) => GALAXY_CIRCLE(radius * GALAXY_REACH),
  scenario_square: () => ({ shape: "square", half: SCENARIO_HALF_EXTENT * GALAXY_REACH }),
};

/**
 * How far out a new system may stand for a galaxy of `radius`: `edge`'s circle or square widened by
 * the core's reach, or null for a save that records no radius.
 */
export function reachOf(edge: MapEdge, radius: number): MapExtent | null {
  return REACHES[edge](radius);
}

/** The edge of the map: a save's galaxy radius, null when it records none, else the scenario square. */
export function mapExtent(kind: DocumentKind | null, radius: number): MapExtent | null {
  return kind === null ? SCENARIO_SQUARE : extentOf(DOCUMENT_KINDS[kind].mapEdge, radius);
}

/** Whether `p` lies on or inside the map's edge. */
export function insideExtent(extent: MapExtent, p: Pt): boolean {
  return extent.shape === "circle"
    ? Math.hypot(p.x, p.y) <= extent.radius
    : Math.abs(p.x) <= extent.half && Math.abs(p.y) <= extent.half;
}

/** Where a point may stand along one axis inside `extent`, with `other` its place along the other. */
export function rangeInside(extent: MapExtent, other: number): { min: number; max: number } {
  const max =
    extent.shape === "circle"
      ? Math.floor(Math.sqrt(Math.max(0, extent.radius ** 2 - other ** 2)))
      : extent.half;
  return { min: -max, max };
}

/** How far from the origin the map reaches: its circle's radius, or out to its square's corners. */
export function mapReach(kind: DocumentKind | null, radius: number): number {
  const extent = mapExtent(kind, radius) ?? SCENARIO_SQUARE;
  return extent.shape === "circle" ? extent.radius : extent.half * Math.SQRT2;
}

export { L_CLUSTER };

/** Room left around a save's L-Cluster systems, so the circle reads as a region and not a hull. */
const L_CLUSTER_MARGIN = 15;
const L_CLUSTER_MIN_RADIUS = 30;

/** Whether the initializer or a star flag marks a save's system as part of the L-Cluster. */
export function isLClusterSystem(system: SystemNode): boolean {
  return (
    system.initializer.startsWith(LCLUSTER_PREFIX) ||
    system.flags.some((f) => f.name.startsWith(LCLUSTER_PREFIX))
  );
}

/**
 * The circle the L-Cluster guide draws: for a scenario the game's fixed one, and for a save the
 * circle about the systems marked as the cluster, falling back to the fixed one when it has none.
 */
export function lClusterGuide(kind: DocumentKind | null, systems: Iterable<SystemNode>): Guide {
  return kind === null ? L_CLUSTER : L_CLUSTER_GUIDES[DOCUMENT_KINDS[kind].lCluster](systems);
}

function markedClusterGuide(systems: Iterable<SystemNode>): Guide {
  const members = [...systems].filter(isLClusterSystem);
  if (members.length === 0) return L_CLUSTER;
  const xs = members.map((s) => s.x);
  const ys = members.map((s) => s.y);
  const x = (Math.min(...xs) + Math.max(...xs)) / 2;
  const y = (Math.min(...ys) + Math.max(...ys)) / 2;
  const reach = Math.max(...members.map((s) => Math.hypot(s.x - x, s.y - y)));
  return { x, y, radius: Math.max(L_CLUSTER_MIN_RADIUS, reach + L_CLUSTER_MARGIN) };
}

const L_CLUSTER_GUIDES: Readonly<Record<LClusterGuide, (systems: Iterable<SystemNode>) => Guide>> =
  {
    marked_systems: markedClusterGuide,
    fixed: () => L_CLUSTER,
  };
