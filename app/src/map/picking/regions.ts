import { inRing, type Region } from "../../lib/geometry/polygon";
import type { Pt } from "../../lib/geometry/pt";

/** A traced region and its bounds in world units: min x, min y, max x, max y. */
export interface Outlined {
  outline: Region;
  bounds: readonly number[];
}

/** Whether `p` lies inside one of `region`'s polygons and outside that polygon's holes. */
export function inRegion(p: Pt, region: Region): boolean {
  return region.some(
    ([outer, ...holes]) => inRing(p, outer) && !holes.some((hole) => inRing(p, hole)),
  );
}

/** The keys of the regions holding `p`, in the order `regions` lists them. */
export function regionsAt<K>(p: Pt, regions: Iterable<readonly [K, Outlined]>): K[] {
  const out: K[] = [];
  for (const [key, { outline, bounds }] of regions) {
    if (p.x < bounds[0] || p.y < bounds[1] || p.x > bounds[2] || p.y > bounds[3]) continue;
    if (inRegion(p, outline)) out.push(key);
  }
  return out;
}
