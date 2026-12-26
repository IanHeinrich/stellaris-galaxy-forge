/** One table of what can end or interrupt a stroke, run over every tool on the map. */
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/brushEdits", { spy: true });
vi.mock("../../store/editor/editorEdits", { spy: true });
// One seed for every stroke, so a stroke laid twice places the same systems.
vi.mock("../../lib/random", async (actual) => ({
  ...(await actual<object>()),
  newSeed: () => 5,
}));

import type { Pt } from "../../lib/geometry/pt";
import type { Tool } from "../../lib/tools";
import * as brushEdits from "../../store/editor/brushEdits";
import { applyOp, applySymmetric } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { OPEN_RESULT } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { lanesTo, systemNode } from "../../test/builders";
import type { Surface } from "../../test/canvas";
import type { DragState, MapLayer } from "../layers/MapLayer";
import { current, installControllerHooks, key, mapOver } from "./controllerHarness";

installControllerHooks();

const SYSTEMS = [
  systemNode({ id: 1, x: -50, lanes: lanesTo(2) }),
  systemNode({ id: 2, x: 50, lanes: lanesTo(1) }),
  systemNode({ id: 3, y: 60 }),
];

interface Stroke {
  name: string;
  tool: Tool;
  from: Pt;
  to: Pt;
  shift?: boolean;
  /** What a stroke let go at `to` leaves, as `left` reads it. */
  leaves: object;
}

const NOTHING = { sent: [], marks: [], shape: null, selection: [] };
const ROW = { from: { x: -70, y: 0 }, to: { x: 70, y: 0 } };

const STROKES: Stroke[] = [
  {
    name: "Select moving a system",
    tool: "select",
    from: { x: -50, y: 0 },
    to: { x: -50, y: -40 },
    leaves: { ...NOTHING, sent: ["MoveSystem"] },
  },
  {
    name: "Select dragging a lane",
    tool: "select",
    from: { x: -50, y: 0 },
    to: { x: 0, y: 60 },
    shift: true,
    leaves: { ...NOTHING, sent: ["AddLane"] },
  },
  {
    name: "Select drawing a box",
    tool: "select",
    from: { x: -90, y: -40 },
    to: { x: 90, y: 40 },
    leaves: { ...NOTHING, selection: [1, 2] },
  },
  { name: "Paint", tool: "paint", ...ROW, leaves: { ...NOTHING, sent: ["paintStroke"] } },
  { name: "Erase", tool: "erase", ...ROW, leaves: { ...NOTHING, sent: ["eraseStroke"] } },
  {
    name: "Connect",
    tool: "connect",
    from: { x: 0, y: 60 },
    to: { x: 50, y: 0 },
    leaves: { ...NOTHING, sent: ["connectStroke"] },
  },
  { name: "Cut", tool: "cut", ...ROW, leaves: { ...NOTHING, sent: ["cutLanes"] } },
  { name: "Height", tool: "height", ...ROW, leaves: { ...NOTHING, sent: ["SetSystemHeights"] } },
  { name: "Spread", tool: "spread", ...ROW, leaves: { ...NOTHING, sent: ["spreadStroke"] } },
  { name: "Flag", tool: "flag", ...ROW, leaves: { ...NOTHING, sent: ["flagStroke"] } },
  { name: "Shape", tool: "shape", ...ROW, leaves: { ...NOTHING, shape: "circle" } },
  { name: "Territory", tool: "territory", ...ROW, leaves: { ...NOTHING, marks: [1, 2] } },
];

const sent: string[] = [];

/** Every edit a tool can send, by name, none of them reaching the core. */
function recordEdits(): void {
  const log = (name: string) => async () => {
    sent.push(name);
    return true;
  };
  sent.length = 0;
  for (const name of [
    "paintStroke",
    "eraseStroke",
    "connectStroke",
    "cutLanes",
    "spreadStroke",
    "flagStroke",
  ] as const) {
    vi.mocked(brushEdits[name]).mockReset().mockImplementation(log(name));
  }
  for (const apply of [applyOp, applySymmetric]) {
    vi.mocked(apply)
      .mockReset()
      .mockImplementation(async (source) => {
        const op = typeof source === "function" ? await source() : source;
        if (op) sent.push(op.type);
        return true;
      });
  }
}

/** What the strokes so far have changed: the edits sent, and what a tool keeps in the stores. */
async function left() {
  await Promise.resolve();
  const tools = useToolStore.getState();
  return {
    sent: [...sent],
    marks: [...tools.marks.keys()],
    shape: tools.pendingShape?.shape.kind ?? null,
    selection: useEditorStore.getState().selection,
  };
}

interface Held {
  surface: Surface;
  /** The stroke's end on the screen, where the pointer is. */
  at: Pt;
  start: Pt;
  shiftKey: boolean;
  /** Where the canvas says the pointer is an idle one of this tool's. */
  idle: string;
  previews: () => { ghosts: boolean; rubber: boolean };
}

/** The map with `stroke` pressed and dragged to its end, the button still down. */
function held(stroke: Stroke): Held {
  let drag: DragState | null = null;
  const layer = { setDragState: (d: DragState | null) => (drag = d) } as unknown as MapLayer;
  useToolStore.setState({
    tool: stroke.tool,
    size: 40,
    symmetry: { kind: "off" },
    heightMode: "raise",
    flagName: "a_flag",
    territoryTo: 1,
  });
  const { cam, surface } = mapOver(SYSTEMS, [layer]);
  const start = cam.worldToScreen(stroke.from.x, stroke.from.y);
  const at = cam.worldToScreen(stroke.to.x, stroke.to.y);
  const shiftKey = stroke.shift ?? false;
  surface.fire("pointermove", at.x, at.y, { buttons: 0 });
  const idle = surface.style.cursor;
  press({ surface, start, at, shiftKey });
  const previews = () => ({
    ghosts: drag !== null,
    rubber: useMapChromeStore.getState().gesture === "connecting",
  });
  return { surface, at, start, shiftKey, idle, previews };
}

/** Presses the left button and drags to the stroke's end, a frame or two passing on the way. */
function press({ surface, start, at, shiftKey }: Omit<Held, "idle" | "previews">): void {
  surface.fire("pointerdown", start.x, start.y, { buttons: 1, shiftKey });
  surface.fire("pointermove", at.x, at.y, { buttons: 1, shiftKey });
  now += 32;
}

/** Whether a tool holds a stroke, which is when it keeps an Esc from the app. */
const busy = () => key("keydown", "Escape")();

let now = 0;

beforeEach(() => {
  recordEdits();
  now = 0;
  vi.stubGlobal("performance", { now: () => now });
  // Frames never run by themselves: a held Spread stroke asks for another in each.
  let handle = 0;
  vi.stubGlobal("requestAnimationFrame", () => ++handle);
});

describe.each(STROKES)("$name", (stroke) => {
  it("is let go with the left button", async () => {
    const { surface, at } = held(stroke);
    expect(sent).toEqual([]);
    surface.fire("pointerup", at.x, at.y);
    expect(await left()).toEqual(stroke.leaves);
    expect(busy()).toBe(false);
  });

  it.each<[string, (h: Held) => void]>([
    ["Esc", () => void key("keydown", "Escape")],
    ["a cancelled pointer", ({ surface, at }) => surface.fire("pointercancel", at.x, at.y)],
    [
      "the canvas losing the pointer",
      ({ surface, at }) => surface.fire("lostpointercapture", at.x, at.y),
    ],
    [
      "a release the window never heard",
      ({ surface, at }) => surface.fire("pointermove", at.x, at.y, { buttons: 0 }),
    ],
    ["the window losing focus", () => void key("blur", "")],
    ["the document closing", () => useGalaxyStore.getState().clear()],
    [
      "another document opening",
      () =>
        useGalaxyStore
          .getState()
          .load({ ...OPEN_RESULT.galaxy, systems: [...SYSTEMS], nebulae: [] }),
    ],
    ["another scene being shown", () => current().deactivate()],
  ])("is dropped by %s, leaving nothing", async (how, interrupt) => {
    const h = held(stroke);
    interrupt(h);
    expect(await left()).toEqual(NOTHING);
    expect(h.previews()).toEqual({ ghosts: false, rubber: false });
    expect(h.surface.style.cursor).not.toBe("grabbing");
    if (how === "another scene being shown") return;
    expect(busy()).toBe(false);

    h.surface.fire("pointermove", h.at.x + 5, h.at.y, { buttons: 0 });
    h.surface.fire("pointerup", h.at.x + 5, h.at.y);
    expect(await left()).toEqual(NOTHING);
  });

  it.each([
    ["right", 2, 2],
    ["middle", 1, 4],
  ])(
    "goes on through a %s press, and ends where the left button is let go",
    async (_, button, bit) => {
      const h = held(stroke);
      const { surface, at } = h;
      surface.fire("pointermove", at.x, at.y, { button, buttons: 1 | bit });
      expect(sent).toEqual([]);
      surface.fire("pointermove", at.x, at.y, { button: 0, buttons: bit });
      expect(await left()).toEqual(stroke.leaves);
      surface.fire("pointermove", at.x + 9, at.y, { buttons: bit });
      surface.fire("pointerup", at.x + 9, at.y, { button });
      expect(await left()).toEqual(stroke.leaves);
      expect(busy()).toBe(false);
      expect(surface.style.cursor).not.toBe("grabbing");
    },
  );

  it.each([
    ["right", 2, 2],
    ["middle", 1, 4],
  ])("goes on after a %s button pressed and let go", async (_, button, bit) => {
    const { surface, at } = held(stroke);
    surface.fire("pointermove", at.x, at.y, { button, buttons: 1 | bit });
    surface.fire("pointermove", at.x, at.y, { button, buttons: 1 });
    expect(sent).toEqual([]);
    surface.fire("pointerup", at.x, at.y);
    expect(await left()).toEqual(stroke.leaves);
  });

  it("can be made after one was dropped", async () => {
    const h = held(stroke);
    key("keydown", "Escape");
    h.surface.fire("pointerup", h.at.x, h.at.y);
    press(h);
    h.surface.fire("pointerup", h.at.x, h.at.y);
    expect(await left()).toEqual(stroke.leaves);
  });
});
