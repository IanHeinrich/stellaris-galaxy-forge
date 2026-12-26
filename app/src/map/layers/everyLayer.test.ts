import {
  BitmapText,
  Container,
  EventBoundary,
  Graphics,
  Matrix,
  RenderLayer,
  type Renderer,
  Sprite,
  Texture,
} from "pixi.js";
import "pixi.js/events";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RenderContext } from "../RenderContext";

const held = vi.hoisted(() => ({ over: {} as Partial<RenderContext> }));

vi.mock("../../api/invoke");
vi.mock("../../api/gamedata", () => import("../../test/textures"));
vi.mock("../../lib/geometry/territoryClient", async (original) => {
  const actual = await original<typeof import("../../lib/geometry/territoryClient")>();
  return { ...actual, WorkerTerritoryClient: actual.InlineTerritoryClient };
});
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
import { readTree } from "../../test/files";
import { GalaxyScene } from "../GalaxyScene";
import { showGhosts } from "../interaction/moveDrag";
import { drawOps, stubTextMeasurement } from "./fixture";
import { hoverAnswer } from "./hoverMarks";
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

/** Draws the frame every move since the last one asked for, as the map's controller would. */
function frame(): void {
  for (const draw of frames.splice(0)) draw(0);
  if (!scene) return;
  scene.tick();
  const at = scene.cam.worldTransform({ x: 0, y: 0, scaleX: 1, scaleY: 1 });
  scene.root.position.set(at.x, at.y);
  scene.root.scale.set(at.scaleX, at.scaleY);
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

const PLACES = ["mark", "star", "ground"] as const;
type Place = (typeof PLACES)[number];

interface Case {
  kind: "save" | "scenario";
  scale: number;
  tilt: number;
  /** The layers that draw nothing of a system at this zoom. */
  silent: readonly MapLayerId[];
  /** The layers that say something here, and what the pointer rests on to hear it. */
  tips: readonly `${MapLayerId} ${Place}`[];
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

const SAVE_TIPS: Case["tips"] = [
  "bypasses mark",
  "issues mark",
  "special mark",
  "precursors star",
  "precursors ground",
];

const CASES: Case[] = [
  { kind: "save", scale: DETAIL_SCALE * 2, tilt: 0, silent: [], tips: SAVE_TIPS },
  { kind: "save", scale: DETAIL_SCALE * 2, tilt: 40, silent: [], tips: SAVE_TIPS },
  {
    kind: "save",
    scale: 1,
    tilt: 40,
    silent: ["labels", "details", "precursorRings"],
    // A waystation's badge is a ring alone once names show.
    tips: [...SAVE_TIPS, "waylines mark"],
  },
  {
    kind: "scenario",
    scale: DETAIL_SCALE * 2,
    tilt: 0,
    silent: [],
    tips: ["bypasses mark", "feZones mark", "issues mark", "special mark", "spawns mark"],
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
      const strongest = (marks: Marks) => Math.max(0, ...marks.values());
      const faint = marking.filter(
        (layer) => strongest(layerMarks(layer, to)) < strongest(before.get(layer.id)!) - 1e-6,
      );
      expect(faint.map(({ id }) => id)).toEqual(["lanes"]);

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

function itemsUnder(root: Container): Container[] {
  return [root, ...root.children.flatMap(itemsUnder)];
}

/** Everything under `c` in the order PixiJS draws it, the last on top. */
function drawOrder(c: Container, within: RenderLayer | null = null): Container[] {
  if (c.parentRenderLayer && c.parentRenderLayer !== within) return [];
  const [drawn, into] =
    c instanceof RenderLayer ? [c.renderLayerChildren, c] : [c.children, within];
  return [c, ...drawn.flatMap((child) => drawOrder(child, into))];
}

/** Whether `item`, or what holds it, is lifted out of its own place in the drawing order. */
function isRaised(item: Container): boolean {
  for (let c: Container | null = item; c; c = c.parent) if (c.parentRenderLayer) return true;
  return false;
}

describe("what moves with a dragged system", () => {
  const ghostsOf = (ids: readonly number[]) =>
    ids.map((id) => {
      const { x, y } = useGalaxyStore.getState().systems.get(id)!;
      return { id, x: x + 9, y: y + 7 };
    });
  const DRAGS: Record<string, { ids: readonly number[]; turn: number | null }> = {
    "one system": { ids: [DRAGGED], turn: null },
    "a group": { ids: [DRAGGED, NEIGHBOUR], turn: null },
    "a rotation": { ids: [DRAGGED, NEIGHBOUR], turn: 30 },
  };

  describe.each(Object.entries(DRAGS))("in a drag of %s", (_name, { ids, turn }) => {
    it.each(CASES)(
      "is drawn over all that stands on a $kind at scale $scale leaning $tilt",
      (open_) => {
        const { made } = open(open_);
        made.highlights.setSelection(ids);
        frame();
        const usual = drawOrder(made.root);
        showGhosts(made.drawn, ghostsOf(ids), turn);
        frame();

        const order = drawOrder(made.root);
        const raised = new Set(order.filter(isRaised));
        const ringed = new Set(itemsUnder(made.highlights.container));
        const follows = (item: Container) => raised.has(item) && !ringed.has(item);
        const known = new Set(usual);
        expect(order.filter((item) => known.has(item) && follows(item))).toEqual(
          usual.filter(follows),
        );
        const drawnNow = new Set(order);
        expect(usual.filter((item) => !drawnNow.has(item))).toEqual([]);
        const place = new Map(order.map((item, i) => [item, i]));
        const lastStanding = Math.max(...order.map((item, i) => (isRaised(item) ? 0 : i)));
        for (const id of ids) {
          const at = made.drawn.at(useGalaxyStore.getState().systems.get(id)!);
          const under = made.layers.flatMap((layer) =>
            [...layerMarks(layer, at).keys()]
              .filter((item) => near(item, at) && place.get(item)! < lastStanding)
              .map((item) => `${layer.id}: ${item.label || item.constructor.name}`),
          );
          expect(under).toEqual([]);

          const top = (layerId: string) =>
            Math.max(
              -1,
              ...made.layers
                .filter((layer) => layer.id === layerId)
                .flatMap((layer) =>
                  [...layerMarks(layer, at).keys()].map((item) => place.get(item)!),
                ),
            );
          const names = [top("labels"), top("details")].filter((i) => i >= 0);
          for (const name of names) expect(name).toBeGreaterThan(top("highlights"));
        }

        const { systems, applyDelta } = useGalaxyStore.getState();
        const before = ids.map((id) => systems.get(id)!);
        const ENDS: Record<string, () => void> = {
          "a cancel": () => {},
          "a drop": () => applyDelta({ systems: before.map((s) => ({ ...s, x: s.x + 9 })) }),
          "an undo": () => applyDelta({ systems: before }),
        };
        for (const [end, edit] of Object.entries(ENDS)) {
          if (end !== "an undo") showGhosts(made.drawn, ghostsOf(ids), turn);
          frame();
          edit();
          showGhosts(made.drawn, []);
          frame();
          const after = drawOrder(made.root);
          expect([end, after.filter(isRaised)]).toEqual([end, []]);
          expect(after.filter((item) => known.has(item))).toEqual(
            usual.filter((item) => after.includes(item)),
          );
        }
      },
    );
  });
});

function layerItems({ container, overlay }: MapLayer): Container[] {
  return [...itemsUnder(container), ...(overlay ? itemsUnder(overlay) : [])];
}

/** Places tried on a mark, from one edge of its bounds to the other, for one the pointer can rest on. */
const TRIED = [0, 0.1, 0.25, 0.5, 0.75, 0.9, 1];

/** A point of the canvas where `item` is what the pointer finds, and no star is. */
function pointOn(made: GalaxyScene, item: Container, star: Pt): Pt | null {
  const boundary = new EventBoundary(made.root);
  const { minX, minY, maxX, maxY } = item.getLocalBounds();
  for (const kx of TRIED) {
    for (const ky of TRIED) {
      const at = item.toGlobal({ x: minX + kx * (maxX - minX), y: minY + ky * (maxY - minY) });
      if (Math.hypot(at.x - star.x, at.y - star.y) < 15) continue;
      if (boundary.hitTest(at.x, at.y) === item) return { x: at.x, y: at.y };
    }
  }
  return null;
}

type Opened = ReturnType<typeof open>;

/** Something that takes the pointer off what it rests on at `at`, and what gives it back, if anything does. */
interface Interruption {
  start(opened: Opened, at: Pt, layer: MapLayer): void;
  end?(opened: Opened, at: Pt): void;
  cursor?: string;
}

const INTERRUPTIONS: Record<string, Interruption> = {
  "a drag that starts on it": {
    start: ({ canvas }, at) => {
      canvas.fire("pointerdown", at.x, at.y);
      canvas.fire("pointermove", at.x + 90, at.y + 70);
      canvas.fire("pointermove", at.x, at.y);
    },
    end: ({ canvas }, at) => canvas.fire("pointercancel", at.x, at.y),
  },
  "a selection box drawn across it": {
    start: ({ canvas }, at) => {
      canvas.fire("pointerdown", 5, 5);
      canvas.fire("pointermove", 90, 90);
      canvas.fire("pointermove", at.x, at.y);
    },
    end: ({ canvas }, at) => canvas.fire("pointerup", at.x, at.y, { buttons: 0 }),
  },
  "a pan with the middle button": {
    start: ({ canvas }, at) => {
      canvas.fire("pointerdown", at.x, at.y, { button: 1, buttons: 4 });
      canvas.fire("pointermove", at.x + 30, at.y, { buttons: 4 });
      canvas.fire("pointermove", at.x, at.y, { buttons: 4 });
    },
    end: ({ canvas }, at) => canvas.fire("pointerup", at.x, at.y, { button: 1, buttons: 0 }),
    cursor: "grabbing",
  },
  "a pan with the keys, the pointer moving on": {
    start: ({ made, canvas }, at) => {
      made.panKeys(true);
      canvas.fire("pointermove", at.x + 1, at.y);
      canvas.fire("pointermove", at.x, at.y);
    },
    end: ({ made }) => made.panKeys(false),
    cursor: "grabbing",
  },
  "its layer turned off": { start: (_opened, _at, layer) => layer.setVisible(false) },
  "its layer taken away": { start: (_opened, _at, layer) => layer.destroy() },
  "the camera taking it elsewhere": {
    start: ({ made }) => {
      made.cam.panBy(400, 0);
      frame();
    },
  },
  "another galaxy": { start: () => useGalaxyStore.getState().clear() },
};

describe("what a layer says under the pointer", () => {
  const tooltip = () => useMapChromeStore.getState().tooltip;

  beforeEach(() => {
    // Nothing renders here, so a mark's place is worked out when it is asked for.
    vi.spyOn(Container.prototype, "worldTransform", "get").mockImplementation(function (
      this: Container,
    ) {
      return this.getGlobalTransform(new Matrix(), false);
    });
  });

  afterEach(() => vi.restoreAllMocks());

  /** Rests the pointer where `layer` alone says something of `place`, and says what it says. */
  function rest({ made, canvas, node }: Opened, layer: MapLayer, place: Place) {
    const point = (at: Pt) => canvas.fire("pointermove", at.x, at.y);
    if (place === "star") {
      const star = useGalaxyStore.getState().systems.get(NEIGHBOUR)!;
      const at = made.cam.worldToScreen(star.x, made.drawn.y(star));
      point(at);
      return { at, says: () => layer.systemTip?.(NEIGHBOUR) ?? null };
    }
    if (place === "ground") {
      for (let x = 10; x < 800; x += 20) {
        for (let y = 10; y < 600; y += 20) {
          point({ x, y });
          if (layer.groundTip?.() && useEditorStore.getState().hover === null) {
            return { at: { x, y }, says: () => layer.groundTip?.() ?? null };
          }
        }
      }
      return null;
    }
    const star = made.cam.worldToScreen(node.x, made.drawn.y(node));
    for (const item of layerItems(layer)) {
      const answer = hoverAnswer(item);
      const at = answer?.tip() && pointOn(made, item, star);
      if (!answer || !at) continue;
      point(at);
      expect([layer.id, canvas.style.cursor]).toEqual([layer.id, answer.cursor ?? "help"]);
      return { at, says: () => answer.tip() };
    }
    return null;
  }

  /** Opens `open_` and rests the pointer on what `id` says something of there. */
  function restingOn(open_: Case, id: MapLayerId, place: Place) {
    scene?.dispose();
    const opened = open(open_);
    const { layers } = opened.made;
    for (const each of layers) if (each.id !== id) each.setVisible(false);
    frame();
    const layer = layers.find((each) => each.id === id)!;
    const resting = rest(opened, layer, place);
    const said = resting?.says();
    return resting && said ? { opened, layer, at: resting.at, said } : null;
  }

  it("is shown by no layer itself", () => {
    const files = readTree(
      import.meta.dirname,
      (path) => /\.ts$/.test(path) && !path.endsWith(".test.ts"),
    );
    expect(Object.keys(files)).toContain("PrecursorsLayer.ts");
    const showing = Object.keys(files).filter((path) =>
      /ownedTooltip|showTooltip|\btooltip:/i.test(files[path]),
    );
    expect(showing).toEqual([]);
  });

  it.each(CASES)("goes through one place, on a $kind at scale $scale leaning $tilt", (open_) => {
    const { made } = open(open_);
    frame();
    for (const layer of made.layers) {
      for (const item of layerItems(layer)) {
        const heard = item
          .eventNames()
          .filter((name) => /pointer|mouse|touch|tap|click/.test(String(name)));
        expect([layer.id, heard, item.cursor]).toEqual([layer.id, [], undefined]);
        if (item.isInteractive()) expect([layer.id, !!hoverAnswer(item)]).toEqual([layer.id, true]);
      }
    }
    const ids = made.layers.map(({ id }) => id);
    const telling = ids.flatMap((id) =>
      PLACES.filter((place) => restingOn(open_, id, place)).map((place) => `${id} ${place}`),
    );
    expect(telling.sort()).toEqual([...open_.tips].sort());
  });

  describe.each(Object.entries(INTERRUPTIONS))("is gone in %s", (_how, { start, end, cursor }) => {
    it.each(CASES)("on a $kind at scale $scale leaning $tilt", (open_) => {
      for (const tip of open_.tips) {
        const [id, place] = tip.split(" ") as [MapLayerId, Place];
        const { opened, layer, at, said } = restingOn(open_, id, place)!;
        const { canvas } = opened;
        const resting = canvas.style.cursor;
        expect([tip, tooltip()]).toMatchObject([tip, said]);

        start(opened, at, layer);
        frame();
        expect([tip, tooltip()]).toEqual([tip, null]);
        if (cursor) expect([tip, canvas.style.cursor]).toEqual([tip, cursor]);

        if (!end) continue;
        end(opened, at);
        for (let i = 0; i < 3; i++) frame();
        expect([tip, tooltip()]).toMatchObject([tip, said]);
        expect([tip, canvas.style.cursor]).toEqual([tip, resting]);
      }
    });
  });
});
