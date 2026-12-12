import { describe, expect, it } from "vitest";
import type { Region } from "../../lib/geometry/polygon";
import { boundsOf } from "../layers/regionPainter";
import { inRegion, regionsAt } from "./regions";

/** The square from (x0, y0) to (x1, y1), anticlockwise as a traced outer ring is. */
function square(x0: number, y0: number, x1: number, y1: number) {
  return [
    { x: x0, y: y0 },
    { x: x1, y: y0 },
    { x: x1, y: y1 },
    { x: x0, y: y1 },
  ];
}

/** A 20-wide frame round a hole, and a second piece of the same region off to the right. */
const FRAME: Region = [[square(0, 0, 60, 60), square(20, 20, 40, 40)], [square(100, 0, 120, 20)]];
/** A square overlapping the frame's left side. */
const LEFT: Region = [[square(-20, 0, 10, 60)]];

const outlined = (outline: Region) => ({ outline, bounds: boundsOf(outline) });
const REGIONS = [
  ["frame", outlined(FRAME)],
  ["left", outlined(LEFT)],
] as const;

describe("the regions under a point", () => {
  it("finds a point in any piece of a region and none in its hole", () => {
    expect(inRegion({ x: 10, y: 30 }, FRAME)).toBe(true);
    expect(inRegion({ x: 110, y: 10 }, FRAME)).toBe(true);
    expect(inRegion({ x: 30, y: 30 }, FRAME)).toBe(false);
    expect(inRegion({ x: 80, y: 10 }, FRAME)).toBe(false);
  });

  it("returns every region holding the point, in the order they are listed", () => {
    expect(regionsAt({ x: 5, y: 30 }, REGIONS)).toEqual(["frame", "left"]);
    expect(regionsAt({ x: 5, y: 30 }, [...REGIONS].reverse())).toEqual(["left", "frame"]);
    expect(regionsAt({ x: -10, y: 30 }, REGIONS)).toEqual(["left"]);
    expect(regionsAt({ x: 30, y: 30 }, REGIONS)).toEqual([]);
    expect(regionsAt({ x: 200, y: 30 }, REGIONS)).toEqual([]);
  });
});
