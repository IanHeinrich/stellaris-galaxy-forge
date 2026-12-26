import { Container, Graphics, Sprite, BitmapText, Texture, type Renderer } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RenderContext } from "../RenderContext";

const held = vi.hoisted(() => ({ over: {} as Partial<RenderContext> }));

vi.mock("../../api/invoke");
vi.mock("../../api/gamedata", () => import("../../test/textures"));
vi.mock("../RenderContext", async (original) => {
  const actual = await original<typeof import("../RenderContext")>();
  return { ...actual, renderContext: () => ({ ...actual.renderContext(), ...held.over }) };
});

import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { absoluteHeight } from "../../lib/height";
import { newFeZone } from "../../lib/scenario/feZone";
import { DETAIL_SCALE } from "../../lib/visual/labels";
import { defaultLayers, type MapLayerId } from "../../lib/visual/layerIds";
import { ORIGIN_ALPHA, ORIGIN_LANE_ALPHA } from "../../lib/visual/style";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { OPEN_RESULT } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import type { SystemNode } from "../../generated/SystemNode";
import type { Pt } from "../../lib/geometry/pt";
import { appIssue, lanesTo, placedNode, systemDetails } from "../../test/builders";
import { recordingCanvas, stubWindowKeys } from "../../test/canvas";
import { GalaxyScene } from "../GalaxyScene";
import { drawOps, stubTextMeasurement } from "./fixture";
import type { MapLayer } from "./MapLayer";

stubTextMeasurement();

/** What a layer draws of areas or of the galaxy as a whole, which no one system's drag moves. */
const AREAS: readonly MapLayerId[] = [
  "mapBorder",
  "lCluster",
  "nebulae",
  "owners",
  "precursors",
  "territoryMarks",
];

const DRAGGED = 1;
const NEIGHBOUR = 2;
/** World units either side of a point within which a mark counts as standing on it. */
const NEAR = 0.5;

type Marks = Map<Container, number>;

function near(a: Pt, b: Pt): boolean {
  return Math.hypot(a.x - b.x, a.y - b.y) < NEAR;
}

/** The strongest alpha `g` draws a point of its path with that lies at `p`; 0 for none there. */
function inkAt(g: Graphics, p: Pt): number {
  const inks = drawOps(g)
    .filter(({ points }) =>
      points.some((at) => near({ x: g.x + at.x * g.scale.x, y: g.y + at.y * g.scale.y }, p)),
    )
    .map(({ alpha }) => alpha ?? 1);
  return Math.max(0, ...inks);
}

/** How strongly `item` alone marks `p`: by standing on it, or by a line it draws to it. */
function strengthAt(item: Container, p: Pt): number {
  if (item instanceof Graphics) {
    if (item.context.instructions.length === 0) return 0;
    return near(item, p) ? 1 : inkAt(item, p);
  }
  return (item instanceof Sprite || item instanceof BitmapText) && near(item, p) ? 1 : 0;
}

/** Everything visible under `root` that marks the world point `p`, with how strongly. */
function marksAt(root: Container, p: Pt, share = 1, found: Marks = new Map()): Marks {
  if (!root.visible || !root.renderable) return found;
  const alpha = share * root.alpha;
  const own = alpha * strengthAt(root, p);
  if (own > 0) found.set(root, own);
  if (root.children.length === 0) return found;
  const placed = root.x !== 0 || root.y !== 0;
  if (placed) {
    // A badge or a row: laid out about its own origin, so it stands where its root does.
    if (near(root, p)) found.set(root, alpha);
    return found;
  }
  for (const child of root.children) marksAt(child, p, alpha, found);
  return found;
}

function layerMarks(layer: MapLayer, p: Pt): Marks {
  const marks = marksAt(layer.container, p);
  if (layer.overlay) marksAt(layer.overlay, p, 1, marks);
  return marks;
}

/** What still marks `p` at more than the share a drag leaves of the original. */
function leftAt(layer: MapLayer, p: Pt, before: Marks): string[] {
  return [...layerMarks(layer, p)]
    .filter(([item, alpha]) => {
      const faded = Math.max(ORIGIN_LANE_ALPHA, ORIGIN_ALPHA * (before.get(item) ?? 1));
      return alpha > faded + 1e-6;
    })
    .map(([item]) => `${layer.id}: ${item.label || item.constructor.name}`);
}

const renderer = {
  width: 800,
  height: 600,
  generateTexture: () => new Texture(),
} as unknown as Renderer;

let scene: GalaxyScene | null = null;
let frames: FrameRequestCallback[] = [];

/** Draws the frame every move since the last one asked for. */
function frame(): void {
  for (const draw of frames.splice(0)) draw(0);
  scene?.tick();
}

beforeEach(() => {
  stubWindowKeys();
  frames = [];
  vi.stubGlobal("requestAnimationFrame", (draw: FrameRequestCallback) => frames.push(draw));
  vi.stubGlobal("cancelAnimationFrame", () => undefined);
  vi.stubGlobal(
    "Worker",
    class {
      postMessage(): void {}
      terminate(): void {}
    },
  );
  useEditorStore.setState({ ...useEditorStore.getInitialState() });
  useToolStore.setState({ ...useToolStore.getInitialState(), symmetry: { kind: "off" } });
  useMapChromeStore.setState({ ...useMapChromeStore.getInitialState() });
});

afterEach(() => {
  scene?.dispose();
  scene = null;
  held.over = {};
  vi.unstubAllGlobals();
});

interface Case {
  kind: "save" | "scenario";
  scale: number;
  tilt: number;
  /** The layers that draw nothing of a system at this zoom. */
  silent: readonly MapLayerId[];
  /** The layers with a mark here that says something under the pointer. */
  tips: readonly MapLayerId[];
}

/** A scene over a system with everything on it that a layer can mark, and one lane to the next. */
function open({ kind, scale, tilt }: Case) {
  const save = kind === "save";
  const node = (id: number, x: number, y: number, to: number): SystemNode => ({
    ...placedNode(id, x, y, [to]),
    added: true,
    height: save ? absoluteHeight(40) : undefined,
    flags: [{ name: "precursor_1" }] as SystemNode["flags"],
    ...(save
      ? {}
      : { spawn_weight: 10, fe_zone: newFeZone("e"), fe_link: { custom: true, id: 5, to: [] } }),
  });
  const systems = [
    { ...node(DRAGGED, 30, 20, NEIGHBOUR), prevented: [3] },
    { ...placedNode(NEIGHBOUR, 60, 45), lanes: lanesTo(DRAGGED) },
    placedNode(3, 5, 60),
  ];
  const capabilities = save ? SAVE_CAPABILITIES : SCENARIO_CAPABILITIES;
  useFileSessionStore.setState({ kind, capabilities, path: "a" });
  const layers = Object.fromEntries(Object.keys(defaultLayers(kind)).map((id) => [id, true]));
  useMapChromeStore.setState({ layers: layers as ReturnType<typeof defaultLayers> });
  useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, systems, nebulae: [] });
  held.over = {
    paintLayer: !save,
    details: new Map([[DRAGGED, systemDetails({ id: DRAGGED })]]),
    detailsVersion: 1,
    bypasses: [
      { type: "wormhole", a: DRAGGED, b: NEIGHBOUR },
      { type: "gateway", system: DRAGGED, active: true },
      { type: "other", system: DRAGGED, kind: "relay_bypass" },
    ] as RenderContext["bypasses"],
    waylines: save ? [{ a: DRAGGED, b: NEIGHBOUR, network: 1 }] : [],
    waystations: new Map(save ? [[DRAGGED, { system: DRAGGED, starbase: 1, network: 1 }]] : []),
    special: new Map([
      [
        DRAGGED,
        {
          id: DRAGGED,
          primary: "holy_world",
          kinds: ["holy_world"],
          label: "",
          countries: [],
          label_is_generated_name: false,
          initializer: "",
          initializer_known: true,
          source_file: null,
          flags: [],
        },
      ],
    ]),
    precursors: {
      legend: [{ key: "precursor_1", name: "Vultaum", index: 0, count: 1 }],
      bySystem: new Map([[DRAGGED, ["precursor_1"]]]),
      none: 2,
    },
  };
  const canvas = recordingCanvas();
  const made = new GalaxyScene(renderer, canvas);
  scene = made;
  made.activate();
  made.setTilt(tilt);
  for (const layer of made.layers) {
    layer.setVisible(true);
    layer.setShownKinds?.(new Set(["holy_world"]));
    layer.setIssues?.([appIssue({ code: "system_isolated", systems: [DRAGGED] })]);
    layer.setWatchlist?.([{ colour: 0xffffff, slot: 0, systems: [DRAGGED] }]);
    layer.setOutcome?.(new Map([[DRAGGED, "seat"]]));
  }
  const only = new Set([DRAGGED]);
  made.highlights.setMatched(only);
  made.highlights.setSearched(only);
  made.highlights.setPrepared(only);
  made.highlights.setCutSource(DRAGGED);
  made.highlights.setSelectedLane({ a: DRAGGED, b: NEIGHBOUR });
  made.cam.scale = scale;
  made.cam.x = 30;
  made.cam.y = 20;
  made.cam.rev++;
  made.tick();
  return { made, canvas, node: systems[0] };
}

const SAVE_TIPS: MapLayerId[] = ["bypasses", "issues", "special"];

const CASES: Case[] = [
  { kind: "save", scale: DETAIL_SCALE * 2, tilt: 0, silent: [], tips: SAVE_TIPS },
  { kind: "save", scale: DETAIL_SCALE * 2, tilt: 40, silent: [], tips: SAVE_TIPS },
  {
    kind: "save",
    scale: 1,
    tilt: 40,
    silent: ["labels", "details", "precursorRings"],
    // A waystation's badge is a ring alone once names show.
    tips: [...SAVE_TIPS, "waylines"],
  },
  {
    kind: "scenario",
    scale: DETAIL_SCALE * 2,
    tilt: 0,
    silent: [],
    tips: ["bypasses", "feZones", "issues", "special", "spawns"],
  },
];

describe("a system dragged on the galaxy map", () => {
  it.each(CASES)(
    "leaves nothing of any layer behind on a $kind at scale $scale leaning $tilt",
    (open_) => {
      const { made, canvas, node } = open(open_);
      const from = { x: node.x, y: made.drawn.y(node) };
      const foot = { x: node.x, y: node.y };
      const lift = from.y - foot.y;
      const marking = made.layers.filter(({ id }) => !AREAS.some((area) => area === id));
      const before = new Map(marking.map((layer) => [layer.id, layerMarks(layer, from)]));
      const beforeFoot = new Map(marking.map((layer) => [layer.id, layerMarks(layer, foot)]));
      const unmarked = marking.filter(({ id }) => before.get(id)!.size === 0).map(({ id }) => id);
      expect(unmarked.sort()).toEqual([...open_.silent].sort());

      const press = made.cam.worldToScreen(from.x, from.y);
      canvas.fire("pointermove", press.x, press.y);
      canvas.fire("pointerdown", press.x, press.y);
      canvas.fire("pointermove", press.x + 90, press.y + 70);
      frame();
      const drop = made.cam.screenToWorld(press.x + 90, press.y + 70);
      const to = { x: drop.x, y: drop.y };

      expect(marking.flatMap((layer) => leftAt(layer, from, before.get(layer.id)!))).toEqual([]);
      if (lift !== 0) {
        expect(marking.flatMap((layer) => leftAt(layer, foot, beforeFoot.get(layer.id)!))).toEqual(
          [],
        );
      }
      const missing = marking.filter((layer) => layerMarks(layer, to).size === 0);
      expect(missing.map(({ id }) => id).sort()).toEqual(["lanes", ...open_.silent].sort());

      canvas.fire("pointercancel", press.x, press.y);
      frame();
      for (const layer of marking) {
        expect([layer.id, layerMarks(layer, from).size]).toEqual([
          layer.id,
          before.get(layer.id)!.size,
        ]);
      }
    },
  );
});

/** Every item under `root` that the pointer can be on. */
function hoverable(root: Container): Container[] {
  const own = root.listenerCount("pointerover") > 0 && root.visible ? [root] : [];
  return [...own, ...root.children.flatMap(hoverable)];
}

describe("a mark's tooltip", () => {
  const tooltip = () => useMapChromeStore.getState().tooltip;

  it.each(CASES)(
    "goes with the layer it is on, on a $kind at scale $scale leaning $tilt",
    (open_) => {
      const seen = new Set<MapLayerId>();
      const stuck = new Set<MapLayerId>();
      const count = open(open_).made.layers.flatMap(({ container }) => hoverable(container)).length;
      for (let i = 0; i < count; i++) {
        scene?.dispose();
        const { made } = open(open_);
        const marks = made.layers.flatMap(({ id, container }) =>
          hoverable(container).map((item) => ({ id, item })),
        );
        const { id, item } = marks[i];
        item.emit("pointerover", { global: { x: 1, y: 1 } } as never);
        if (tooltip() === null) continue;
        seen.add(id);
        made.dispose();
        if (tooltip() !== null) stuck.add(id);
        useMapChromeStore.getState().hideTooltip();
      }
      expect([...stuck]).toEqual([]);
      expect([...seen].sort()).toEqual([...open_.tips].sort());
    },
  );
});
