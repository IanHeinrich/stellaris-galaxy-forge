import type { Pt } from "./pt";

/** Where `points` stand on average, and how far the farthest is from there; the origin for none. */
export function spreadOf(points: readonly Pt[]): { mid: Pt; spread: number } {
  const n = points.length;
  if (n === 0) return { mid: { x: 0, y: 0 }, spread: 0 };
  const mid = {
    x: points.reduce((t, p) => t + p.x, 0) / n,
    y: points.reduce((t, p) => t + p.y, 0) / n,
  };
  return { mid, spread: Math.max(...points.map((p) => Math.hypot(p.x - mid.x, p.y - mid.y))) };
}
