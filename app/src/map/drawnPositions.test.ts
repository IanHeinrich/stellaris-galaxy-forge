import { describe, expect, it } from "vitest";
import { OPEN_RESULT } from "../store/fixture";
import { systemNode } from "../test/builders";

import { absoluteHeight } from "../lib/height";
import { GHOST_ALPHA } from "../lib/visual/style";
import { useGalaxyStore } from "../store/galaxyStore";
import { Camera } from "./Camera";
import { DrawnPositions, LIFT_SCALE, type DrawnChange } from "./drawnPositions";
import { dragOf } from "./layers/fixture";

const RAISED = systemNode({ id: 1, x: 40, y: 30, height: absoluteHeight(100) });
const FLAT = systemNode({ id: 2, x: -40, y: 30 });

/** Drawn positions over a galaxy of a raised and a flat system, with every change it sends. */
function over() {
  useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, systems: [RAISED, FLAT] });
  const cam = new Camera();
  cam.setViewport(800, 600);
  const drawn = new DrawnPositions(cam);
  const changes: DrawnChange[] = [];
  drawn.onChange((change) => changes.push(change));
  return { cam, drawn, changes };
}

describe("drawn positions", () => {
  it("are the plane positions while the map lies flat, previews or not", () => {
    const { drawn } = over();
    drawn.setPreview(new Map([[2, 50]]));
    expect(drawn.at(RAISED)).toBe(RAISED);
    expect(drawn.at(FLAT)).toBe(FLAT);
    expect(drawn.reach()).toBe(0);
    expect(drawn.pickGrid()).toBe(useGalaxyStore.getState().grid);
  });

  it("lift a system by half its height times the tangent, which the camera squashes to the sine", () => {
    const { cam, drawn } = over();
    drawn.setTilt(30);
    const tan = Math.tan(Math.PI / 6);
    expect(drawn.y(RAISED)).toBeCloseTo(30 - 100 * LIFT_SCALE * tan);
    expect(drawn.y(FLAT)).toBe(30);
    const plane = cam.worldToScreen(40, 30);
    const star = cam.worldToScreen(40, drawn.y(RAISED));
    expect(plane.y - star.y).toBeCloseTo(100 * LIFT_SCALE * Math.sin(Math.PI / 6) * cam.scale);
    expect(drawn.reach()).toBeCloseTo(100 * LIFT_SCALE * tan);
  });

  it("lift a previewed system by the height it previews", () => {
    const { drawn } = over();
    drawn.setTilt(30);
    drawn.setPreview(new Map([[2, -40]]));
    expect(drawn.y(FLAT)).toBeCloseTo(30 + 40 * LIFT_SCALE * Math.tan(Math.PI / 6));
    expect(drawn.atPoint(FLAT, { x: 0, y: 0 }).y).toBeCloseTo(drawn.y(FLAT) - 30);
  });

  it("name only the systems a change moves", () => {
    const { drawn, changes } = over();
    drawn.setPreview(new Map([[2, 50]]));
    expect(changes).toEqual([
      { moved: new Set(), heights: new Set([2]), leaned: false, drag: null },
    ]);

    drawn.setTilt(30);
    expect(changes[1]).toEqual({
      moved: new Set([1, 2]),
      heights: new Set(),
      leaned: true,
      drag: null,
    });

    drawn.setPreview(new Map([[2, 50]]));
    drawn.setPreview(new Map([[1, 10]]));
    expect(changes[2]).toEqual({
      moved: new Set([1, 2]),
      heights: new Set([1, 2]),
      leaned: false,
      drag: null,
    });
    drawn.setTilt(30);
    expect(changes).toHaveLength(3);
  });

  it("follow a drag, and still say where the system rests and what stands under it", () => {
    const { drawn, changes } = over();
    drawn.setTilt(30);
    changes.length = 0;
    const drags: DrawnChange[] = [];
    drawn.onDrag((change) => drags.push(change));
    const lift = drawn.y(RAISED) - RAISED.y;
    const rest = drawn.at(RAISED);

    const ghost = { id: 1, ...drawn.atPoint(RAISED, { x: 70, y: 50 }) };
    drawn.setDrag(dragOf(ghost));
    expect(drawn.at(RAISED)).toEqual({ id: 1, x: 70, y: 50 + lift });
    expect(drawn.foot(RAISED)).toEqual({ x: 70, y: 50 });
    expect(drawn.restAt(RAISED)).toEqual(rest);
    expect([drawn.markAlpha(1), drawn.markAlpha(2)]).toEqual([GHOST_ALPHA, 1]);

    drawn.setDrag(dragOf({ ...ghost, x: 80 }));
    drawn.setDrag(dragOf({ id: 2, x: 0, y: 0 }));
    drawn.setDrag(null);
    drawn.setDrag(null);
    expect(drags.map(({ moved, drag }) => [[...moved], drag])).toEqual([
      [[1], { regrabbed: true }],
      [[1], { regrabbed: false }],
      [[1, 2], { regrabbed: true }],
      [[2], { regrabbed: true }],
    ]);
    expect(drawn.at(RAISED)).toEqual(rest);
    expect(changes).toEqual([]);
  });

  it("find systems in pick space where they draw, squashed as the screen squashes them", () => {
    const { drawn } = over();
    drawn.setTilt(60);
    const at = drawn.toPick({ x: 40, y: drawn.y(RAISED) });
    expect(drawn.pickGrid()?.nearestSystem(at.x, at.y, 1)?.id).toBe(1);
    drawn.setPreview(new Map([[1, 0]]));
    const plane = drawn.toPick({ x: 40, y: 30 });
    expect(drawn.pickGrid()?.nearestSystem(plane.x, plane.y, 1)?.id).toBe(1);
  });
});
