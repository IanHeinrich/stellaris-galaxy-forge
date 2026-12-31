import type { Pt } from "./pt";

/** How near a lane comes to a system, or to lying along another lane, to count as running into it. */
export const LANE_TOUCH = 0.5;

/** How far `p` is from the segment `a`–`b`. */
export function toSegment(p: Pt, a: Pt, b: Pt): number {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length2 = dx * dx + dy * dy;
  const t = length2 > 0 ? ((p.x - a.x) * dx + (p.y - a.y) * dy) / length2 : 0;
  const s = Math.max(0, Math.min(1, t));
  return Math.hypot(p.x - (a.x + s * dx), p.y - (a.y + s * dy));
}

/** Whether `p` lies on the segment `a`–`b` short of its ends, within `LANE_TOUCH`. */
export function onInside(p: Pt, a: Pt, b: Pt): boolean {
  const away = (q: Pt) => Math.hypot(p.x - q.x, p.y - q.y) > LANE_TOUCH;
  return away(a) && away(b) && toSegment(p, a, b) <= LANE_TOUCH;
}

/**
 * Whether `a`–`b` and `c`–`d` lie along each other for some length, within `LANE_TOUCH`: both
 * on one line, and one's end inside the other or the two the same.
 */
export function overlapping(a: Pt, b: Pt, c: Pt, d: Pt): boolean {
  const near = (p: Pt, q: Pt, r: Pt) => toSegment(p, q, r) <= LANE_TOUCH;
  if (!(near(c, a, b) || near(a, c, d)) || !(near(d, a, b) || near(b, c, d))) return false;
  return (
    onInside(c, a, b) ||
    onInside(d, a, b) ||
    onInside(a, c, d) ||
    onInside(b, c, d) ||
    (near(a, c, d) && near(b, c, d) && near(c, a, b) && near(d, a, b))
  );
}
