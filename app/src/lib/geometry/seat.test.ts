import { describe, expect, it } from "vitest";
import type { Pt } from "./pt";
import { labelOn, seatOf, type Seat } from "./seat";

const ring = (...xy: number[]): Pt[] => {
  const out: Pt[] = [];
  for (let i = 0; i < xy.length; i += 2) out.push({ x: xy[i], y: xy[i + 1] });
  return out;
};

const rect = (x0: number, y0: number, x1: number, y1: number): Pt[] =>
  ring(x0, y0, x1, y0, x1, y1, x0, y1);

/** How near the true square a seat comes. */
const NEAR = 2;

function expectSeat(seat: Seat | null, x: number, y: number, side: number): void {
  expect(seat).not.toBeNull();
  expect(Math.abs(seat!.x - x)).toBeLessThanOrEqual(NEAR);
  expect(Math.abs(seat!.y - y)).toBeLessThanOrEqual(NEAR);
  expect(Math.abs(seat!.side - side)).toBeLessThanOrEqual(NEAR);
}

describe("seatOf", () => {
  it("fills a square piece", () => {
    const seat = seatOf([rect(0, 0, 90, 90)]);
    expectSeat(seat, 45, 45, 90);
    expect(Math.abs(seat!.reach - 45)).toBeLessThanOrEqual(NEAR);
  });

  it("takes the top of a tall piece and the right end of a wide one, where x falls", () => {
    expectSeat(seatOf([rect(0, 0, 60, 300)]), 30, 30, 60);
    expectSeat(seatOf([rect(0, 0, 300, 60)]), 30, 30, 60);
  });

  it("prefers the larger square lower down", () => {
    const tower = ring(100, 0, 150, 0, 150, 200, 250, 200, 250, 350, 0, 350, 0, 200, 100, 200);
    expectSeat(seatOf([tower]), 75, 275, 150);
  });

  it("keeps out of a hole", () => {
    expectSeat(seatOf([rect(0, 0, 300, 120), rect(40, 40, 80, 80)]), 140, 60, 120);
  });

  it("gives a name the room on its own row, which runs past the square", () => {
    const plate = ring(100, 0, 160, 0, 160, 40, 260, 40, 260, 60, 0, 60, 0, 40, 100, 40);
    const seat = seatOf([plate]);
    expectSeat(seat, 130, 30, 60);
    expect(Math.abs(seat!.reach - 130)).toBeLessThanOrEqual(NEAR);
  });

  it("has none for a piece with no room", () => {
    expect(seatOf([ring(0, 0, 10, 0, 20, 0)])).toBeNull();
    expect(seatOf([])).toBeNull();
  });
});

describe("labelOn", () => {
  const seat: Seat = { x: 0, y: 0, side: 100, reach: 60 };

  it("sizes the emblem to the square and the name to the room on its row", () => {
    const { emblem, width, bottom } = labelOn(seat, 14, 100);
    expect(emblem).toBeCloseTo(60);
    expect(width).toBe(120);
    expect(bottom).toBeGreaterThan(emblem / 2);
    expect(bottom).toBeLessThan(50);
  });

  it("writes a short name narrower than its room", () => {
    expect(labelOn(seat, 5, 100).width).toBeCloseTo(60);
  });

  it("lets a name run over the borders of a piece too narrow for it", () => {
    expect(labelOn({ ...seat, side: 30, reach: 12 }, 14, 100).width).toBe(50);
  });

  it("leaves the emblem off a piece too small for one", () => {
    expect(labelOn({ ...seat, side: 15 }, 14, 100).emblem).toBe(0);
    expect(labelOn({ ...seat, side: 18 }, 14, 100).emblem).toBeGreaterThan(0);
  });
});
