import { describe, expect, it } from "vitest";
import type { BodyPlacement, SystemLayout } from "../../lib/details/orbits";
import { drawnRings } from "./geometry";

function placed(id: number, radius: number, ownLine: boolean): BodyPlacement {
  return {
    id,
    x: radius,
    y: 0,
    disc: 1,
    star: false,
    moon: false,
    parent: null,
    ring: { cx: 0, cy: 0, radius },
    ownLine,
    angle: 0,
    light: null,
    band: null,
    turn: null,
    radius: { min: radius, max: radius, step: null, base: null },
  };
}

function layout(bodies: BodyPlacement[], lines: SystemLayout["lines"]): SystemLayout {
  return { bodies, belts: [], lines, innerRadius: 0, fitRadius: 0, largestDisc: 0 };
}

describe("drawnRings", () => {
  it("strokes a body's ring only where its class draws one, and each system line once", () => {
    const rings = drawnRings(
      layout(
        [placed(1, 55, true), placed(2, 115, false)],
        [
          { cx: 0, cy: 0, radius: 55 },
          { cx: 0, cy: 0, radius: 150 },
        ],
      ),
      0.5,
    );
    expect(rings).toEqual([
      { cx: 0, cy: 0, radius: 55 },
      { cx: 0, cy: 0, radius: 150 },
    ]);
  });
});
