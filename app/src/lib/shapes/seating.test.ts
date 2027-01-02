import { expect, it } from "vitest";
import type { Pt } from "../geometry/pt";
import { SeatTable } from "./seatTable";
import { seeded } from "../random";
import { nearestFree } from "./nearestFree";
import { liveSeats, settledSeats } from "./seating";
import { onInside, overlapping } from "../geometry/laneTouch";
import { segmentsCross } from "../geometry/segments";
const make = (r: () => number, n: number, kind: number, innerStays: boolean) => {
  const P = () => ({ x: r() * 200, y: r() * 200 });
  const points = Array.from({ length: n }, (_, i) =>
    kind === 0
      ? { x: i * 10, y: 0 }
      : kind === 1
        ? { x: (i % 6) * 20, y: Math.floor(i / 6) * 20 }
        : P(),
  );
  const wants = Array.from({ length: n }, P);
  const seen = new Set<number>();
  const inner: [number, number][] = [];
  for (let k = 0; k < n * 1.5; k++) {
    const a = Math.floor(r() * n),
      b = Math.floor(r() * n);
    const key = Math.min(a, b) * n + Math.max(a, b);
    if (a !== b && !seen.has(key)) {
      seen.add(key);
      inner.push([a, b]);
    }
  }
  return {
    points,
    wants,
    inner,
    outer: Array.from({ length: 6 }, () => [Math.floor(r() * n), P()] as const),
    territory: wants.flatMap((p, i) =>
      wants.flatMap((q, j) =>
        j > i && Math.hypot(p.x - q.x, p.y - q.y) < 30 ? [[i, j] as const] : [],
      ),
    ),
    innerStays,
    fixedLanes: Array.from({ length: 15 }, () => ({ a: P(), b: P() })),
    fixedSystems: Array.from({ length: 15 }, P),
  };
};
const brute = (p: ReturnType<typeof make>, seats: ArrayLike<number>) => {
  const seg = [
    ...(p.innerStays ? p.inner.map(([a, b]) => [p.points[seats[a]], p.points[seats[b]]]) : []),
    ...p.outer.map(([a, e]) => [p.points[seats[a]], e]),
  ];
  const hit = (a: Pt, b: Pt, c: Pt, d: Pt) => segmentsCross(a, b, c, d) || overlapping(a, b, c, d);
  let k = 0;
  seg.forEach(([a, b], i) => {
    for (const [c, d] of seg.slice(i + 1)) if (hit(a, b, c, d)) k++;
    for (const s of p.fixedLanes) if (hit(a, b, s.a, s.b)) k++;
    if ([...p.points, ...p.fixedSystems].some((q) => onInside(q, a, b))) k++;
  });
  return k;
};
it("counts conflicts and trades exactly as counting afresh does", () => {
  const r = seeded(5);
  for (let t = 0; t < 60; t++) {
    const n = 5 + Math.floor(r() * 25),
      p = make(r, n, t % 3, t % 4 !== 0);
    const table = new SeatTable(
      p,
      p.points.map((_, i) => i),
      [],
      10,
    ).countAll();
    let total = table.total();
    for (let k = 0; k < 60; k++) {
      const i = Math.floor(r() * n),
        j = Math.floor(r() * n);
      if (i === j) continue;
      const d = table.trySwap(i, j, r() * 60 - 10);
      if (d !== null) total += d;
    }
    expect(table.conflicts()).toBe(brute(p, table.seatOf));
    expect(table.total()).toBeCloseTo(total, 6);
    expect([...table.seatOf].map((s) => table.systemIn[s])).toEqual(p.points.map((_, i) => i));
  }
});
it("refuses a trade only when it costs too much", () => {
  const r = seeded(9);
  for (let t = 0; t < 40; t++) {
    const n = 12,
      p = make(r, n, t % 3, true);
    const table = new SeatTable(
      p,
      p.points.map((_, i) => i),
      [],
      10,
    ).countAll();
    for (let k = 0; k < 40; k++) {
      const i = Math.floor(r() * n),
        j = (i + 1 + Math.floor(r() * (n - 1))) % n,
        allowed = r() * 80 - 40;
      const seats = [...table.seatOf];
      [seats[i], seats[j]] = [seats[j], seats[i]];
      const want = new SeatTable(p, seats, [], 10).countAll().total() - table.total();
      const got = table.trySwap(i, j, allowed);
      if (got === null) expect(want).toBeGreaterThan(allowed - 1e-6);
      else expect(got).toBeCloseTo(want, 6);
    }
  }
});
it("seats every system once, costs no more than nearest, repeats itself, takes any count", () => {
  const r = seeded(2);
  for (const n of [2, 3, 4, 11, 30])
    for (const kind of [0, 1, 2]) {
      const p = make(r, n, kind, true);
      const near = nearestFree(p.wants, p.points);
      const toNearest = p.points.map((a, i) =>
        Math.min(...p.points.flatMap((b, j) => (i === j ? [] : Math.hypot(a.x - b.x, a.y - b.y)))),
      );
      const step = toNearest.reduce((sum, d) => sum + d, 0) / n;
      const cost = (s: number[]) => new SeatTable(p, s, [], step).countAll().total();
      const live = liveSeats(p, () => near),
        full = settledSeats(p, near);
      for (const s of [live, full])
        expect([...s].sort((a, b) => a - b)).toEqual(p.points.map((_, i) => i));
      expect(settledSeats(p, near)).toEqual(full);
      expect(cost(full)).toBeLessThanOrEqual(cost(near) + 1e-6);
    }
});
it("holds every system still while the shape only moves", () => {
  const r = seeded(4);
  for (const kind of [0, 1, 2]) {
    const p = make(r, 30, kind, true);
    const near = nearestFree(p.wants, p.points);
    const seats = settledSeats(p, near);
    const stood = seats.map((s) => p.points[s]);
    const by = (q: Pt) => ({ x: q.x + 3, y: q.y - 2 });
    const moved = { ...p, points: p.points.map(by), wants: p.wants.map(by) };
    expect(liveSeats(moved, () => near, stood)).toEqual(seats);
  }
});
it("holds or seats afresh as it would without remembering the last length, however far the shape moves", () => {
  const r = seeded(9);
  let held = 0;
  let fresh = 0;
  for (let k = 0; k < 12; k++) {
    // Without territories, whose gaps can make holding on the shorter of the two every time.
    const p = { ...make(r, 30, 2, true), territory: [] };
    const near = nearestFree(p.wants, p.points);
    const stood = (k % 2 ? near : settledSeats(p, near)).map((s) => p.points[s]);
    for (const far of [0, 1, 5, 40, 200, 900]) {
      const by = (q: Pt) => ({ x: q.x + far, y: q.y - far / 2 });
      const moved = { ...p, points: p.points.map(by), wants: p.wants.map(by) };
      const at = stood.map(by);
      const seats = liveSeats(moved, () => near, at);
      // The same lanes in a list of their own, which nothing is remembered for.
      expect(seats).toEqual(liveSeats({ ...moved, inner: [...p.inner] }, () => near, at));
      liveSeats(p, () => near);
      const same = seats.every((s, i) => moved.points[s].x === at[i].x);
      if (same) held++;
      else fresh++;
    }
  }
  expect(Math.min(held, fresh)).toBeGreaterThan(5);
});
it("resizes or turns a shape without seating afresh, until the lanes are stale or the shape is another", () => {
  const p = { ...make(seeded(4), 36, 1, true), outer: [], territory: [] };
  const near = nearestFree(p.wants, p.points);
  const good = settledSeats(p, near);
  const mid = { x: 50, y: 50 };
  const drag = (grow: number, turn: number, bend: (q: Pt) => Pt, seats: number[]) => {
    const [c, s] = [grow * Math.cos(turn), grow * Math.sin(turn)];
    const move = (q: Pt) => ({
      x: mid.x + (q.x - mid.x) * c - (q.y - mid.y) * s,
      y: mid.y + (q.x - mid.x) * s + (q.y - mid.y) * c,
    });
    const now = {
      ...p,
      points: p.points.map(bend).map(move),
      wants: p.wants.map((q) => ({ x: q.x * grow, y: q.y * grow })),
    };
    let afresh = false;
    const given = liveSeats(p, () => near);
    expect(given).toHaveLength(36);
    const got = liveSeats(
      now,
      () => ((afresh = true), near),
      seats.map((j) => now.points[j]),
    );
    return { afresh, held: got.every((j, i) => j === seats[i]) };
  };
  const same = (q: Pt) => q;
  for (const grow of [0.4, 0.95, 1.05, 3]) {
    expect(drag(grow, 0, same, good)).toEqual({ afresh: false, held: true });
  }
  expect(drag(1, 0.5, same, good)).toEqual({ afresh: false, held: true });
  const mixed = good.map((_, i) => good[(i * 7) % 36]);
  expect(drag(1.05, 0, same, mixed)).toEqual({ afresh: true, held: false });
  // The points nearer the middle pushed out to the edge, as a hollow does.
  const hollow = (q: Pt) => {
    const d = Math.hypot(q.x - mid.x, q.y - mid.y);
    return {
      x: mid.x + (q.x - mid.x) * (0.5 + 35 / d),
      y: mid.y + (q.y - mid.y) * (0.5 + 35 / d),
    };
  };
  expect(drag(1, 0, hollow, good).afresh).toBe(true);
});
