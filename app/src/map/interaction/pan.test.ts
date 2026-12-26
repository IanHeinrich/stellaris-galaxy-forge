/** The map's one pan, started each way, in every tool and in the system view. */
import type { Graphics } from "pixi.js";
import { describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/editorEdits", { spy: true });

vi.mock("../../api/gamedata", () => import("../../test/textures"));
vi.mock("../../store/galaxy/systemGeometry", { spy: true });

import { TOOLS, type Tool } from "../../lib/tools";
import { polarAbout } from "../../lib/details/orbits";
import { applyOp } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { applyGeometry } from "../../store/galaxy/systemGeometry";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { systemNode } from "../../test/builders";
import type { Pt } from "../../lib/geometry/pt";
import { strokes, stubTextMeasurement } from "../layers/fixture";
import type { Surface } from "../../test/canvas";
import type { Camera } from "../Camera";
import type { DragState, MapLayer } from "../layers/MapLayer";
import {
  current,
  draggableSystem,
  installControllerHooks,
  key,
  mapOver,
  systemOver,
} from "./controllerHarness";

installControllerHooks();

const NOTHING = { circle: 0, tooltip: null, hover: null, handles: 0 };

stubTextMeasurement();

/** What a test reads of the map with the pointer resting on something. */
interface Resting {
  cam: Camera;
  surface: Surface;
  /** Where the pointer rests, on the screen. */
  star: Pt;
  /** Where on the screen the point it rests on is now, across. */
  x: () => number;
  /** What follows the pointer about. */
  follows: () => { hover: unknown };
  cursor: () => string;
  /** Where a held thing is drawn. */
  ghost: () => Pt | undefined;
}

/** The system view with the pointer resting at `at`, where a belt's handle is unless given. */
function restingInSystem(at: Pt = { x: 0, y: 120 }): Resting {
  const { cam, surface, scene } = systemOver(draggableSystem());
  const hover = vi.spyOn(scene, "hover");
  const reveal = vi.spyOn(scene, "revealHandles");
  const star = cam.worldToScreen(at.x, at.y);
  surface.fire("pointermove", star.x, star.y, { buttons: 0 });
  return {
    cam,
    surface,
    star,
    x: () => cam.worldToScreen(at.x, at.y).x,
    follows: () => ({
      circle: 0,
      tooltip: useMapChromeStore.getState().tooltip?.title ?? null,
      hover: hover.mock.lastCall?.[0] ?? null,
      handles: reveal.mock.lastCall?.[0] ? 1 : 0,
    }),
    cursor: () => surface.style.cursor,
    ghost: () => scene.context().wormholes[0],
  };
}

/** `tool` on the map with the pointer resting on system 1. */
function resting(tool: Tool | "system"): Resting {
  if (tool === "system") return restingInSystem();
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
  const follows = () => ({
    circle: strokes(circle).length,
    tooltip: useMapChromeStore.getState().tooltip?.title ?? null,
    hover: useEditorStore.getState().hover,
    handles: 0,
  });
  const cursor = () => surface.style.cursor;
  const ghost = () => drag?.ghosts[0];
  const x = () => cam.worldToScreen(0, 0).x;
  return { cam, surface, star, x, follows, cursor, ghost };
}

describe.each([...TOOLS.map(({ id }) => id), "system" as const])("a pan with %s", (tool) => {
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
    const { surface, star, x } = resting(tool);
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

  it.each<[string, (map: Resting) => number]>([
    [
      "the right button",
      ({ surface, star }) => {
        surface.fire("pointerdown", star.x, star.y, { button: 2, buttons: 2 });
        return 2;
      },
    ],
    [
      "the left button, its gesture dropped by Esc",
      ({ surface, star }) => {
        surface.fire("pointerdown", star.x, star.y, { buttons: 1 });
        surface.fire("pointermove", star.x + 30, star.y, { buttons: 1 });
        key("keydown", "Escape");
        return 1;
      },
    ],
  ])("takes down what follows the pointer with %s held", (_, hold) => {
    const map = resting(tool);
    const { surface, star } = map;
    const held = hold(map);
    surface.fire("pointermove", star.x, star.y, { buttons: held });
    surface.fire("pointermove", star.x, star.y, { button: 1, buttons: 4 | held });
    expect(map.follows()).toEqual(NOTHING);
    surface.fire("pointermove", star.x + 30, star.y, { buttons: 4 | held });
    expect(map.follows()).toEqual(NOTHING);
    surface.fire("pointermove", star.x + 30, star.y, { button: 1, buttons: held });
    surface.fire("pointermove", star.x + 30, star.y, { buttons: held });

    current().panKeys(true);
    expect(map.follows()).toEqual(NOTHING);
    map.cam.panBy(30, 0);
    current().follow();
    expect(map.follows()).toEqual(NOTHING);
    expect(map.cursor()).toBe("grabbing");
  });

  it("ends when the window loses focus", () => {
    const { surface, star, cursor, x } = resting(tool);
    surface.fire("pointerdown", star.x, star.y, { button: 1, buttons: 4 });
    key("blur", "");
    expect(cursor()).not.toBe("grabbing");
    surface.fire("pointermove", star.x + 30, star.y, { buttons: 4 });
    expect(x()).toBeCloseTo(star.x);
  });

  it("ends at Esc, which goes no further, and at a release the window never heard", () => {
    const { surface, star, cursor, x } = resting(tool);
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

describe("the pan keys held during a drag", () => {
  it.each<[string, () => Resting, (under: Pt) => object, () => unknown[], number]>([
    [
      "a system",
      () => resting("select"),
      ({ x, y }) => ({
        type: "MoveSystem",
        system: 1,
        x: expect.closeTo(x),
        y: expect.closeTo(y),
      }),
      () => vi.mocked(applyOp).mock.calls,
      0.01,
    ],
    [
      "a wormhole in the system view",
      () => restingInSystem({ x: 0, y: 200 }),
      (under) => {
        const { radius, angle } = polarAbout(under, { x: 0, y: 0 });
        const to = { radius: Math.round(radius), angle: Math.round(angle) };
        return { kind: "moveWormhole", system: 5, wormhole: 30, ...to };
      },
      () => vi.mocked(applyGeometry).mock.calls,
      3,
    ],
  ])(
    "keep %s under the pointer, with a grabbing hand, and send what the release says",
    (_, rest, sends, calls, within) => {
      vi.mocked(applyOp).mockReset().mockResolvedValue(true);
      vi.mocked(applyGeometry).mockReset().mockResolvedValue(true);
      const { cam, surface, star, cursor, ghost } = rest();
      const at = { x: star.x + 20, y: star.y };
      surface.fire("pointerdown", star.x, star.y, { buttons: 1 });
      surface.fire("pointermove", at.x, at.y, { buttons: 1 });
      current().panKeys(true);
      cam.panBy(-60, 0);
      current().follow();
      expect(cursor()).toBe("grabbing");
      const under = cam.screenToWorld(at.x, at.y);
      const drawn = ghost()!;
      expect(Math.hypot(drawn.x - under.x, drawn.y - under.y)).toBeLessThan(within);
      current().panKeys(false);
      surface.fire("pointerup", at.x, at.y, { buttons: 0 });
      expect(calls()).toEqual([[sends(under)]]);
    },
  );
});

describe("a map taken down", () => {
  it("lets go of the system the pointer was resting on", () => {
    const { follows } = resting("select");
    expect(follows().hover).toBe(1);
    current().dispose();
    expect(follows()).toEqual(NOTHING);
  });
});
