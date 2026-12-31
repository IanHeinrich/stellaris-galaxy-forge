import { LANE_TOUCH } from "../geometry/laneTouch";

/** Whether `a`–`b` and `c`–`d` cross, or lie along each other for some length. */
export function clash(
  ax: number,
  ay: number,
  bx: number,
  by: number,
  cx: number,
  cy: number,
  dx: number,
  dy: number,
): boolean {
  if (ax < cx - LANE_TOUCH && ax < dx - LANE_TOUCH && bx < cx - LANE_TOUCH && bx < dx - LANE_TOUCH)
    return false;
  if (ax > cx + LANE_TOUCH && ax > dx + LANE_TOUCH && bx > cx + LANE_TOUCH && bx > dx + LANE_TOUCH)
    return false;
  if (ay < cy - LANE_TOUCH && ay < dy - LANE_TOUCH && by < cy - LANE_TOUCH && by < dy - LANE_TOUCH)
    return false;
  if (ay > cy + LANE_TOUCH && ay > dy + LANE_TOUCH && by > cy + LANE_TOUCH && by > dy + LANE_TOUCH)
    return false;
  const ux = bx - ax;
  const uy = by - ay;
  const vx = dx - cx;
  const vy = dy - cy;
  const c1 = ux * (cy - ay) - uy * (cx - ax);
  const d1 = ux * (dy - ay) - uy * (dx - ax);
  const a2 = vx * (ay - cy) - vy * (ax - cx);
  const b2 = vx * (by - cy) - vy * (bx - cx);
  if (c1 * d1 < 0 && a2 * b2 < 0) return true;
  // Lying along each other takes an end of each side near the other's line; few pairs come this far.
  const u = LANE_TOUCH * Math.sqrt(ux * ux + uy * uy) + 1e-9;
  const v = LANE_TOUCH * Math.sqrt(vx * vx + vy * vy) + 1e-9;
  if (Math.abs(c1) > u && Math.abs(a2) > v) return false;
  if (Math.abs(d1) > u && Math.abs(b2) > v) return false;
  // What `overlapping` asks, without making a point of each end: a line's lanes all come here.
  const cOn = nearLane(cx, cy, ax, ay, bx, by);
  const dOn = nearLane(dx, dy, ax, ay, bx, by);
  const aOn = nearLane(ax, ay, cx, cy, dx, dy);
  const bOn = nearLane(bx, by, cx, cy, dx, dy);
  if (!(cOn || aOn) || !(dOn || bOn)) return false;
  return (
    (cOn && apart(cx, cy, ax, ay) && apart(cx, cy, bx, by)) ||
    (dOn && apart(dx, dy, ax, ay) && apart(dx, dy, bx, by)) ||
    (aOn && apart(ax, ay, cx, cy) && apart(ax, ay, dx, dy)) ||
    (bOn && apart(bx, by, cx, cy) && apart(bx, by, dx, dy)) ||
    (aOn && bOn && cOn && dOn)
  );
}

/** Whether two ends are too far apart to be the same place. */
function apart(ax: number, ay: number, bx: number, by: number): boolean {
  return (ax - bx) * (ax - bx) + (ay - by) * (ay - by) > LANE_TOUCH * LANE_TOUCH;
}

/** Whether `p` comes within `LANE_TOUCH` of the lane `a`–`b`. */
function nearLane(px: number, py: number, ax: number, ay: number, bx: number, by: number): boolean {
  const dx = bx - ax;
  const dy = by - ay;
  const length2 = dx * dx + dy * dy;
  const t = length2 > 0 ? ((px - ax) * dx + (py - ay) * dy) / length2 : 0;
  const s = t < 0 ? 0 : t > 1 ? 1 : t;
  return !apart(px, py, ax + s * dx, ay + s * dy);
}
