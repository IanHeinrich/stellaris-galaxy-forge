import type { Symmetry } from "../geometry/symmetry";
import type { PlacementRules } from "../placement/rules";
import { laidCount, leastSpacing } from "./placement";
import { specOf } from "./specs";
import type { PendingShape, SpacedFill } from "./types";

/** The closest a fill is searched down to when it spreads the selection, in world units. */
const CLOSEST_FILL = 1;

/** How near, as a share, the search for a fill's spacing comes to the widest that lays the count. */
const SPACING_PRECISION = 0.005;

const SYMMETRY_OFF: Symmetry = { kind: "off" };

/**
 * The widest spacing at which `pending`'s fill lays at least `n` points, to within
 * `SPACING_PRECISION`; null when even the closest lays fewer. A fill is laid nearest the centre
 * first and the first `n` are kept, so the widest spacing that still lays `n` spreads them over
 * the whole shape. The search starts from the spacing the shape's area and edge give for `n`.
 */
export function arrangeSpacing(
  pending: PendingShape & { fill: SpacedFill },
  rules: PlacementRules,
  n: number,
): number | null {
  const capped = { ...rules, cap: n };
  const enough = (spacing: number) => laidCount(pending, SYMMETRY_OFF, capped, spacing) >= n;
  const closest = Math.max(CLOSEST_FILL, rules.minGap);
  const guess = Math.max(closest, leastSpacing(pending.shape, pending.fill, SYMMETRY_OFF, capped));
  let lo = guess;
  let hi = guess;
  // Past twice its size a fill lays only its edge's fewest points, which may already be enough.
  const widest = Math.max(2 * closest, 2 * specOf(pending.shape).size(pending.shape));
  if (enough(guess)) {
    do {
      lo = hi;
      hi *= 2;
      if (hi >= widest) return enough(widest) ? widest : bisect(lo, widest);
    } while (enough(hi));
  } else {
    do {
      hi = lo;
      if (lo <= closest) return null;
      lo = Math.max(closest, lo / 2);
    } while (!enough(lo));
  }
  return bisect(lo, hi);

  /** The widest spacing between `from`, which lays enough, and `to`, which doesn't. */
  function bisect(from: number, to: number): number {
    let [enoughAt, shortAt] = [from, to];
    while (shortAt / enoughAt > 1 + SPACING_PRECISION) {
      const mid = Math.sqrt(enoughAt * shortAt);
      if (enough(mid)) enoughAt = mid;
      else shortAt = mid;
    }
    return enoughAt;
  }
}

/** The last spacing searched for, and what it was searched for. */
let spacingCache: { key: string; spacing: number | null } | null = null;

/**
 * `arrangeSpacing`, kept while only the shape's place changes: a fill is laid in the shape's own
 * frame, so moving the shape lays the same pattern and a drag searches once.
 */
export function spacingFor(
  pending: PendingShape & { fill: SpacedFill },
  rules: PlacementRules,
  n: number,
): number | null {
  const { shape, fill, extras, seed } = pending;
  const placeless = shape.kind === "line" ? shape : { ...shape, centre: { x: 0, y: 0 } };
  const key = JSON.stringify([placeless, fill, extras, seed, n, rules.minGap]);
  if (spacingCache?.key !== key) {
    spacingCache = { key, spacing: arrangeSpacing(pending, rules, n) };
  }
  return spacingCache.spacing;
}
