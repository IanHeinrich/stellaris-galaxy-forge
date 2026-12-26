/** The map's one pan, started each way and in every tool. */
import type { Graphics } from "pixi.js";
import { describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/editorEdits", { spy: true });

import { TOOLS, type Tool } from "../../lib/tools";
import { applyOp } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { systemNode } from "../../test/builders";
import { strokes } from "../layers/fixture";
import type { DragState, MapLayer } from "../layers/MapLayer";
import { current, installControllerHooks, key, mapOver } from "./controllerHarness";

installControllerHooks();

const NOTHING = { circle: 0, tooltip: null, hover: null };

/** `tool` on the map with the pointer resting on system 1. */
function resting(tool: Tool) {
  // Frames never run by themselves: a held Spread stroke asks for another in each.
  let handle = 0;
  vi.stubGlobal("requestAnimationFrame", () => ++handle);
  useToolStore.setState({ tool, size: 40, symmetry: { kind: "off" }, territoryTo: 1 });
  let drag: DragState | null = null;
  const layer = { setDragState: (d: DragState | null) => (drag = d) } as unknown as MapLayer;
  const { cam, surface, highlights } = mapOver([systemNode({ id: 1 })], [layer]);
  const star = cam.worldToScreen(0, 0);
  surface.fire("pointermove", star.x, star.y, { buttons: 0 });
  const circle = highlights.brush.container.getChildByLabel("brushCircle") as Graphics;
  /** What follows the pointer about: the brush circle, the tooltip and the hovered system. */
  const follows = () => ({
    circle: strokes(circle).length,
    tooltip: useMapChromeStore.getState().tooltip?.title ?? null,
    hover: useEditorStore.getState().hover,
  });
  const cursor = () => surface.style.cursor;
  const ghost = () => drag?.ghosts[0];
  return { cam, surface, star, follows, cursor, ghost };
}

describe.each(TOOLS.map(({ id }) => id))("a pan with the %s tool", (tool) => {
  it.each<[string, (surface: ReturnType<typeof resting>) => () => void]>([
    [
      "the middle button",
      ({ surface, star }) => {
        surface.fire("pointerdown", star.x, star.y, { button: 1, buttons: 4 });
        return () => surface.fire("pointerup", star.x, star.y, { button: 1, buttons: 0 });
      },
    ],
    [
      "the pan keys",
      () => {
        current().panKeys(true);
        return () => current().panKeys(false);
      },
    ],
  ])("by %s shows a grabbing hand alone, and gives the pointer back", (_, start) => {
    const map = resting(tool);
    const before = { follows: map.follows(), cursor: map.cursor() };
    // Nothing follows the Shape tool's pointer.
    if (tool !== "shape") expect(before.follows).not.toEqual(NOTHING);

    const end = start(map);
    expect(map.cursor()).toBe("grabbing");
    expect(map.follows()).toEqual(NOTHING);
    map.surface.fire("pointermove", map.star.x, map.star.y);
    expect(map.cursor()).toBe("grabbing");
    expect(map.follows()).toEqual(NOTHING);
    key("keydown", "Alt");
    key("keyup", "Alt");
    expect(map.follows()).toEqual(NOTHING);

    end();
    expect({ follows: map.follows(), cursor: map.cursor() }).toEqual(before);
  });

  it("follows the middle button, and stops though the left one was pressed meanwhile", () => {
    const { cam, surface, star } = resting(tool);
    const x = () => cam.worldToScreen(0, 0).x;
    surface.fire("pointerdown", star.x, star.y, { button: 1, buttons: 4 });
    surface.fire("pointermove", star.x + 30, star.y, { buttons: 4 });
    expect(x()).toBeCloseTo(star.x + 30);
    surface.fire("pointermove", star.x + 30, star.y, { button: 0, buttons: 5 });
    surface.fire("pointermove", star.x + 30, star.y, { button: 1, buttons: 1 });
    surface.fire("pointermove", star.x + 60, star.y, { buttons: 1 });
    expect(x()).toBeCloseTo(star.x + 30);
    surface.fire("pointerup", star.x + 60, star.y, { button: 0, buttons: 0 });
    surface.fire("pointermove", star.x + 90, star.y, { buttons: 0 });
    expect(x()).toBeCloseTo(star.x + 30);
  });

  it("ends at Esc, which goes no further, and at a release the window never heard", () => {
    const { cam, surface, star, cursor } = resting(tool);
    const x = () => cam.worldToScreen(0, 0).x;
    surface.fire("pointerdown", star.x, star.y, { button: 1, buttons: 4 });
    expect(key("keydown", "Escape")()).toBe(true);
    expect(cursor()).not.toBe("grabbing");
    surface.fire("pointermove", star.x + 30, star.y, { buttons: 4 });
    surface.fire("pointerup", star.x + 30, star.y, { button: 1, buttons: 0 });
    expect(x()).toBeCloseTo(star.x);

    surface.fire("pointerdown", star.x, star.y, { button: 1, buttons: 4 });
    surface.fire("pointermove", star.x + 30, star.y, { buttons: 0 });
    expect(cursor()).not.toBe("grabbing");
    expect(x()).toBeCloseTo(star.x);
  });
});

describe("the pan keys held during a system drag", () => {
  it("keep the system under the pointer, with a grabbing hand, and send what the release says", () => {
    vi.mocked(applyOp).mockReset().mockResolvedValue(true);
    const { cam, surface, star, cursor, ghost } = resting("select");
    const at = { x: star.x + 20, y: star.y };
    surface.fire("pointerdown", star.x, star.y, { buttons: 1 });
    surface.fire("pointermove", at.x, at.y, { buttons: 1 });
    current().panKeys(true);
    cam.panBy(-60, 0);
    current().follow();
    expect(cursor()).toBe("grabbing");
    const under = cam.screenToWorld(at.x, at.y);
    expect(ghost()).toMatchObject({ x: expect.closeTo(under.x), y: expect.closeTo(under.y) });
    current().panKeys(false);
    surface.fire("pointerup", at.x, at.y, { buttons: 0 });
    expect(vi.mocked(applyOp).mock.calls).toEqual([
      [{ type: "MoveSystem", system: 1, x: expect.closeTo(under.x), y: expect.closeTo(under.y) }],
    ]);
  });
});

describe("a map taken down", () => {
  it("lets go of the system the pointer was resting on", () => {
    const { follows } = resting("select");
    expect(follows().hover).toBe(1);
    current().dispose();
    expect(follows()).toEqual(NOTHING);
  });
});
