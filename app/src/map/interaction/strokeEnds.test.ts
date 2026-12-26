/** One table of what can end or interrupt a stroke, run over every tool on the map and every drag in a system. */
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/brushEdits", { spy: true });
vi.mock("../../store/editor/editorEdits", { spy: true });
vi.mock("../../api/gamedata", () => import("../../test/textures"));
vi.mock("../../store/galaxy/systemGeometry", { spy: true });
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
import { useDetailsStore } from "../../store/detailsStore";
import { OPEN_RESULT } from "../../store/fixture";
import { applyGeometry } from "../../store/galaxy/systemGeometry";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { lanesTo, systemNode } from "../../test/builders";
import type { Surface } from "../../test/canvas";
import type { Camera } from "../Camera";
import type { DragState, MapLayer } from "../layers/MapLayer";
import { stubTextMeasurement } from "../layers/fixture";
import {
  current,
  draggableSystem,
  installControllerHooks,
  key,
  mapOver,
  systemOver,
} from "./controllerHarness";

installControllerHooks();
stubTextMeasurement();

const SYSTEMS = [
  systemNode({ id: 1, x: -50, lanes: lanesTo(2) }),
  systemNode({ id: 2, x: 50, lanes: lanesTo(1) }),
  systemNode({ id: 3, y: 60 }),
];

interface Stroke {
  name: string;
  /** The tool on the galaxy map, or the system view. */
  tool: Tool | "system";
  from: Pt;
  to: Pt;
  shift?: boolean;
  /** What a stroke let go at `to` leaves, as `left` reads it. */
  leaves: object;
  /** The cursor over what it left, where that is not the one before the press. */
  cursor?: string;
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
  { name: "Shape", tool: "shape", ...ROW, leaves: { ...NOTHING, shape: "circle" }, cursor: "grab" },
  { name: "Territory", tool: "territory", ...ROW, leaves: { ...NOTHING, marks: [1, 2] } },
];

/** A drag in the system view that sends `intent`. */
const inSystem = (name: string, from: Pt, to: Pt, intent: string): Stroke => ({
  name: `The system view moving ${name}`,
  tool: "system",
  from,
  to,
  leaves: { ...NOTHING, sent: [intent] },
});

STROKES.push(
  inSystem("a body", { x: 90, y: 0 }, { x: 64, y: 64 }, "move"),
  inSystem("a wormhole", { x: 0, y: 200 }, { x: 60, y: 260 }, "moveWormhole"),
  inSystem("a megastructure", { x: 0, y: -200 }, { x: 60, y: -260 }, "moveMegastructure"),
  inSystem("a fleet", { x: -200, y: 0 }, { x: -260, y: 60 }, "moveFleet"),
  inSystem("a belt", { x: 0, y: 120 }, { x: 0, y: 160 }, "setBeltRadius"),
  inSystem("the inner radius", { x: 0, y: 400 }, { x: 0, y: 340 }, "innerRadius"),
);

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
  vi.mocked(applyGeometry)
    .mockReset()
    .mockImplementation((intent) => log(intent.kind)());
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
  /** The cursor there before the press. */
  idle: string;
  previews: () => { ghosts: boolean; rubber: boolean };
  /** The document closing, and another opening, under the view. */
  close: () => void;
  reopen: () => void;
}

/** What a stroke's tool or the system view shows, before anything is pressed. */
type View = Pick<Held, "surface" | "previews" | "close" | "reopen"> & { cam: Camera };

function systemView(): View {
  const { cam, surface, scene } = systemOver(draggableSystem());
  return {
    cam,
    surface,
    previews: () => {
      scene.tick();
      return { ghosts: scene.context().drag !== null, rubber: false };
    },
    close: () => useDetailsStore.getState().clear(),
    reopen: () => useDetailsStore.setState({ details: new Map([[5, draggableSystem()]]) }),
  };
}

function galaxyView(tool: Tool): View {
  let drag: DragState | null = null;
  const layer = { setDragState: (d: DragState | null) => (drag = d) } as unknown as MapLayer;
  useToolStore.setState({
    tool,
    size: 40,
    symmetry: { kind: "off" },
    heightMode: "raise",
    flagName: "a_flag",
    territoryTo: 1,
  });
  return {
    ...mapOver(SYSTEMS, [layer]),
    previews: () => ({
      ghosts: drag !== null,
      rubber: useMapChromeStore.getState().gesture === "connecting",
    }),
    close: () => useGalaxyStore.getState().clear(),
    reopen: () =>
      useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, systems: [...SYSTEMS], nebulae: [] }),
  };
}

/** The map with `stroke` pressed and dragged to its end, the button still down. */
function held(stroke: Stroke): Held {
  const { cam, surface, ...view } =
    stroke.tool === "system" ? systemView() : galaxyView(stroke.tool);
  const start = cam.worldToScreen(stroke.from.x, stroke.from.y);
  const at = cam.worldToScreen(stroke.to.x, stroke.to.y);
  const shiftKey = stroke.shift ?? false;
  surface.fire("pointermove", at.x, at.y, { buttons: 0, shiftKey });
  const idle = surface.style.cursor;
  press({ surface, start, at, shiftKey });
  return { surface, at, start, shiftKey, idle, ...view };
}

/** Presses the left button and drags to the stroke's end, a frame or two passing on the way. */
function press({
  surface,
  start,
  at,
  shiftKey,
}: Pick<Held, "surface" | "start" | "at" | "shiftKey">): void {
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
    const { surface, at, shiftKey, idle } = held(stroke);
    expect(sent).toEqual([]);
    surface.fire("pointerup", at.x, at.y, { shiftKey });
    expect(await left()).toEqual(stroke.leaves);
    expect(surface.style.cursor).toBe(stroke.cursor ?? idle);
    expect(busy()).toBe(false);
  });

  it.each<[string, (h: Held) => void]>([
    ["Esc", () => void key("keydown", "Escape")],
    [
      "a cancelled pointer",
      ({ surface, at, shiftKey }) => surface.fire("pointercancel", at.x, at.y, { shiftKey }),
    ],
    [
      "the canvas losing the pointer",
      ({ surface, at, shiftKey }) => surface.fire("lostpointercapture", at.x, at.y, { shiftKey }),
    ],
    [
      "a release the window never heard",
      ({ surface, at, shiftKey }) =>
        surface.fire("pointermove", at.x, at.y, { buttons: 0, shiftKey }),
    ],
    ["the window losing focus", () => void key("blur", "")],
    ["the document closing", ({ close }) => close()],
    ["another document opening", ({ reopen }) => reopen()],
    ["another scene being shown", () => current().deactivate()],
  ])("is dropped by %s, leaving nothing", async (how, interrupt) => {
    const h = held(stroke);
    interrupt(h);
    expect(await left()).toEqual(NOTHING);
    expect(h.previews()).toEqual({ ghosts: false, rubber: false });
    expect(h.surface.style.cursor).toBe(how === "another scene being shown" ? "" : h.idle);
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
      const { surface, at, shiftKey } = h;
      surface.fire("pointermove", at.x, at.y, { button, buttons: 1 | bit });
      expect(sent).toEqual([]);
      surface.fire("pointermove", at.x, at.y, { button: 0, buttons: bit });
      expect(await left()).toEqual(stroke.leaves);
      surface.fire("pointermove", at.x, at.y + 9, { buttons: bit, shiftKey });
      surface.fire("pointerup", at.x, at.y + 9, { button, shiftKey });
      expect(await left()).toEqual(stroke.leaves);
      expect(busy()).toBe(false);
      expect(surface.style.cursor).toBe(stroke.cursor ?? h.idle);
    },
  );

  it.each([
    ["right", 2, 2],
    ["middle", 1, 4],
  ])("goes on after a %s button pressed and let go", async (_, button, bit) => {
    const { surface, at, shiftKey, idle } = held(stroke);
    surface.fire("pointermove", at.x, at.y, { button, buttons: 1 | bit });
    surface.fire("pointermove", at.x, at.y, { button, buttons: 1 });
    expect(sent).toEqual([]);
    surface.fire("pointerup", at.x, at.y, { shiftKey });
    expect(await left()).toEqual(stroke.leaves);
    expect(surface.style.cursor).toBe(stroke.cursor ?? idle);
  });

  it("can be made after one was dropped", async () => {
    const h = held(stroke);
    key("keydown", "Escape");
    h.surface.fire("pointerup", h.at.x, h.at.y);
    press(h);
    h.surface.fire("pointerup", h.at.x, h.at.y, { shiftKey: h.shiftKey });
    expect(await left()).toEqual(stroke.leaves);
    expect(h.surface.style.cursor).toBe(stroke.cursor ?? h.idle);
  });
});
