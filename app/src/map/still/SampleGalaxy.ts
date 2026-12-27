import { Container, Graphics, type Renderer } from "pixi.js";
import type { GalaxyView } from "../../generated/GalaxyView";
import type { NameTemplate } from "../../generated/NameTemplate";
import type { SystemNode } from "../../generated/SystemNode";
import type { Pt } from "../../lib/geometry/pt";
import type { Segment } from "../../lib/geometry/segments";
import { InlineTerritoryClient } from "../../lib/geometry/territoryClient";
import { SpatialGrid } from "../../lib/spatialGrid";
import { EMPIRE_LABEL_MAX_SCALE } from "../../lib/visual/labels";
import { ACCENT_COLOR } from "../../lib/visual/style";
import { onTextures } from "../../lib/visual/textures";
import { Camera } from "../Camera";
import { DrawnPositions } from "../drawnPositions";
import { dashedLine } from "../layers/dashes";
import { LabelsLayer } from "../layers/LabelsLayer";
import { LanesLayer } from "../layers/LanesLayer";
import { ringNew } from "../layers/highlights/AddSystemMark";
import type { MapLayer } from "../layers/MapLayer";
import { OwnersLayer } from "../layers/OwnersLayer";
import { SystemsLayer } from "../layers/SystemsLayer";
import { EMPTY_CONTEXT, renderContext, type RenderContext } from "../RenderContext";
import {
  drawStill,
  keptMount,
  lookThrough,
  type StillFrame,
  type StillMount,
} from "./stillRenderer";

/** The galaxy map's layers a sample draws, from the bottom up; its territories are traced at once. */
const LAYERS = [
  { id: "owners", make: () => new OwnersLayer(new InlineTerritoryClient()) },
  { id: "lanes", make: (_: Renderer, drawn: DrawnPositions) => new LanesLayer(drawn) },
  { id: "systems", make: (r: Renderer, drawn: DrawnPositions) => new SystemsLayer(r, drawn) },
  { id: "labels", make: (_: Renderer, drawn: DrawnPositions) => new LabelsLayer(drawn) },
] as const satisfies readonly {
  id: MapLayer["id"];
  make: (renderer: Renderer, drawn: DrawnPositions) => MapLayer;
}[];
export type SampleLayerId = (typeof LAYERS)[number]["id"];

/** Some systems to draw as the galaxy map draws them: a part of the open galaxy, or a made-up one. */
export interface GalaxySample {
  readonly systems: readonly SystemNode[];
  /** The systems whose names show, at any scale. */
  readonly named: ReadonlySet<number>;
  /** Lanes that don't stand yet, each dashed in the accent colour. */
  readonly planned: readonly Segment[];
  /** Where new systems go, each ringed as the map rings one being added. */
  readonly marked?: readonly Pt[];
  /** Systems to pick out, each under a dot in the accent colour. */
  readonly spots?: readonly Pt[];
  readonly layers: readonly SampleLayerId[];
  /** What the layers read of a made-up galaxy in place of the open one's, such as its owners. */
  readonly over?: Partial<RenderContext>;
  /** The world point in the middle, and the pixels to a world unit. */
  readonly centre: Pt;
  readonly scale: number;
  /** The world units across that a frame too narrow for them at `scale` shows smaller instead. */
  readonly across?: number;
}

const UNNAMED: NameTemplate = { key: "", literal: true, variables: [] };
/** A planned lane's dashes and the gaps between them, and its width, in screen pixels. */
const PLANNED = { dash: 4, gap: 3, width: 1.5 };
/** The radius of a new system's ring, in screen pixels. */
const RING_PX = 7;
/** The radius of a spot, in screen pixels. */
const SPOT_PX = 4;

/** What the layers draw `sample` from: the open document's game data and names, and only its systems. */
export function sampleContext({ systems, named, over }: GalaxySample): RenderContext {
  const nodes = systems.map((s) => (named.has(s.id) ? s : { ...s, name: UNNAMED }));
  const grid = new SpatialGrid();
  grid.build(nodes);
  const open = renderContext();
  return {
    ...open,
    // A new one each time, which has every layer start afresh.
    galaxy: {} as GalaxyView,
    // The label layer shows a scenario's names however far out the map is, and a save's only near.
    capabilities: { ...open.capabilities, scripted_owners: true },
    territoriesShown: false,
    initializerLabels: false,
    systems: new Map(nodes.map((s) => [s.id, s])),
    grid,
    nebulae: EMPTY_CONTEXT.nebulae,
    bypasses: EMPTY_CONTEXT.bypasses,
    waylines: EMPTY_CONTEXT.waylines,
    waystations: EMPTY_CONTEXT.waystations,
    owners: EMPTY_CONTEXT.owners,
    table: EMPTY_CONTEXT.table,
    special: EMPTY_CONTEXT.special,
    precursors: EMPTY_CONTEXT.precursors,
    hiddenInitializers: EMPTY_CONTEXT.hiddenInitializers,
    hiddenCountries: EMPTY_CONTEXT.hiddenCountries,
    hiddenOwners: EMPTY_CONTEXT.hiddenOwners,
    starTints: true,
    details: EMPTY_CONTEXT.details,
    ...over,
  };
}

/**
 * A few systems drawn still by the galaxy map's own layers, one sample at a time. The layers are
 * kept between samples, and a sample is drawn again as each piece of its art lands.
 */
export class SampleGalaxy implements StillMount<GalaxySample> {
  private readonly cam = new Camera();
  private readonly drawn = new DrawnPositions(this.cam);
  private readonly root = new Container();
  private readonly planned = new Graphics();
  private readonly marks = new Graphics({ label: "newSystems" });
  private readonly spots = new Graphics({ label: "spots" });
  /** The empires' names and emblems, over every layer. */
  private readonly names = new Container({ label: "names" });
  private readonly layers: { id: SampleLayerId; layer: MapLayer }[];
  private shown: StillFrame | null = null;
  private due = false;

  constructor(private readonly renderer: Renderer) {
    this.layers = LAYERS.map(({ id, make }) => ({ id, layer: make(renderer, this.drawn) }));
    for (const { id, layer } of this.layers) {
      // Under the stars its lanes run between.
      if (id === "systems") this.root.addChild(this.planned, this.marks);
      this.root.addChild(layer.container);
    }
    for (const { layer } of this.layers) if (layer.overlay) this.names.addChild(layer.overlay);
    this.root.addChild(this.names);
    this.root.addChild(this.spots);
    // After the layers' own, which dress their systems in the art that landed.
    onTextures(() => this.drawSoon());
  }

  show(sample: GalaxySample, frame: StillFrame): void {
    this.shown = frame;
    const { cam } = this;
    cam.setViewport(frame.width, frame.height);
    const { centre, scale, across } = sample;
    const fitted = across === undefined ? scale : Math.min(scale, frame.width / across);
    cam.easeTo(centre.x, centre.y, fitted, 0);
    const ctx = sampleContext(sample);
    for (const { id, layer } of this.layers) {
      const asked = sample.layers.includes(id);
      layer.setVisible(asked);
      if (!asked) continue;
      // Before the rebuild too: a territory is stroked for the scale it is traced at.
      layer.onViewport(cam, ctx);
      layer.rebuild(ctx);
      layer.onViewport(cam, ctx);
    }
    // The map fades them out over a moment, which a still would catch halfway.
    this.names.visible = cam.scale < EMPIRE_LABEL_MAX_SCALE;
    const px = 1 / cam.scale;
    this.planned.clear();
    for (const { a, b } of sample.planned) {
      dashedLine(this.planned, a, b, PLANNED.dash * px, PLANNED.gap * px);
    }
    if (sample.planned.length > 0) {
      this.planned.stroke({ color: ACCENT_COLOR, width: PLANNED.width * px });
    }
    this.marks.clear();
    for (const at of sample.marked ?? []) ringNew(this.marks, at, { radius: RING_PX, px });
    this.spots.clear();
    for (const { x, y } of sample.spots ?? []) this.spots.circle(x, y, SPOT_PX * px);
    if (sample.spots?.length) this.spots.fill(ACCENT_COLOR);
    this.draw();
  }

  leave(canvas: HTMLCanvasElement): void {
    if (this.shown?.canvas !== canvas) return;
    this.shown = null;
    for (const { layer } of this.layers) layer.rebuild(EMPTY_CONTEXT);
  }

  private drawSoon(): void {
    if (this.due || this.shown === null) return;
    this.due = true;
    requestAnimationFrame(() => {
      this.due = false;
      this.draw();
    });
  }

  private draw(): void {
    if (this.shown === null) return;
    lookThrough(this.root, this.cam);
    drawStill(this.renderer, this.root, this.shown);
  }
}

/** The one sample of a galaxy the windows share. */
export const sampleGalaxy = keptMount((renderer) => new SampleGalaxy(renderer));
