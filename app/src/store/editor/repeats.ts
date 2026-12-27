/** Where a system added under the global symmetry goes: its place, and the images that have room. */
import type { Capabilities } from "../../generated/Capabilities";
import { documentCapabilities } from "../../lib/capabilities";
import type { Pt } from "../../lib/geometry/pt";
import type { Symmetry } from "../../lib/geometry/symmetry";
import { insideExtent } from "../../lib/guides";
import { blockerWithin } from "../../lib/placement/ground";
import {
  PLACEMENT_RULES,
  placementBounds,
  systemsPath,
  type PlacementBounds,
} from "../../lib/placement/rules";
import { symmetricCopies } from "../../lib/placement/symmetricCopies";
import type { SpatialGrid } from "../../lib/spatialGrid";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useToolStore } from "../toolStore";

/** Where a system goes under the global symmetry, and how many of its copies had no room. */
interface Repeats {
  points: Pt[];
  leftOut: number;
}

/**
 * What an added system's copies hold to. A scenario takes systems any distance apart, so its
 * copies keep the gap a save's do, and they may stand past its edge.
 */
function copyBounds(capabilities: Capabilities | null, radius: number): PlacementBounds {
  return systemsPath(documentCapabilities({ capabilities })) === "statements"
    ? { edge: null, gap: PLACEMENT_RULES.rolled.minGap }
    : placementBounds(capabilities, radius);
}

/**
 * Where a new system at (x, y) goes under `symmetry`: there first, then at each image a shape
 * could place a point at, inside the edge and clear of every other system by the gap.
 */
function repeatedAt(
  x: number,
  y: number,
  symmetry: Symmetry,
  grid: SpatialGrid | null,
  { edge, gap }: PlacementBounds,
): Repeats {
  const [asked, ...images] = symmetricCopies([{ x, y }], symmetry).points;
  const placed = [asked];
  for (const p of images) {
    if (edge !== null && !insideExtent(edge, p)) continue;
    if (grid !== null && blockerWithin(grid, p, gap) !== null) continue;
    if (placed.some((q) => Math.hypot(p.x - q.x, p.y - q.y) < gap)) continue;
    placed.push(p);
  }
  return { points: placed, leftOut: 1 + images.length - placed.length };
}

/** What the global symmetry makes of a system added at (x, y): how many, itself included. */
export function useRepeats(x: number, y: number): { placed: number; leftOut: number } {
  const symmetry = useToolStore((s) => s.symmetry);
  const grid = useGalaxyStore((s) => s.grid);
  const capabilities = useFileSessionStore((s) => s.capabilities);
  const radius = useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0);
  const { points, leftOut } = repeatedAt(x, y, symmetry, grid, copyBounds(capabilities, radius));
  return { placed: points.length, leftOut };
}

/** `repeatedAt` as the open document and the tools stand. */
export function repeatedNow(x: number, y: number): Repeats {
  const { grid, galaxy } = useGalaxyStore.getState();
  const { capabilities } = useFileSessionStore.getState();
  const bounds = copyBounds(capabilities, galaxy?.galaxy_radius ?? 0);
  return repeatedAt(x, y, useToolStore.getState().symmetry, grid, bounds);
}
