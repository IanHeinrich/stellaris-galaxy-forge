import { Container, type Renderer } from "pixi.js";
import type { PlacedBody } from "../../../generated/PlacedBody";
import type { PlacedSystem } from "../../../generated/PlacedSystem";
import { NO_GEOMETRY } from "../../../lib/details/geometryAdapters";
import type { SceneLayerId } from "../../../lib/visual/layerIds";
import { onTextures } from "../../../lib/visual/textures";
import { useGameDataStore } from "../../../store/gameDataStore";
import { Camera } from "../../Camera";
import {
  drawStill,
  keptMount,
  lookThrough,
  type StillFrame,
  type StillMount,
} from "../../still/stillRenderer";
import { EMPTY_SYSTEM_CONTEXT, systemContext, type SystemContext } from "../context";
import { addDrawnLayers } from "../drawnLayers";
import { BodiesLayer } from "../layers/BodiesLayer";
import { HighlightLayer } from "../layers/HighlightLayer";
import { NO_HIGHLIGHT, type SystemLayer } from "../layers/SystemLayer";
import { bakeSceneTextures } from "../layers/textures";
import { readSystemSources } from "../sources";
import { bodyPlace } from "./bodyPlace";
import { framed, readable } from "./framing";

/** A picture is of what stands in the system, whatever the map's own switches say. */
const SHOWN: Readonly<Record<SceneLayerId, boolean>> = Object.freeze({
  labels: false,
  details: false,
  nebulae: false,
  bypasses: true,
  orbitRadii: false,
  megastructures: true,
});
/** Where a new body goes is a matter of the bodies alone. */
const BODIES_ONLY: Readonly<Record<SceneLayerId, boolean>> = Object.freeze({
  ...SHOWN,
  bypasses: false,
  megastructures: false,
});
const NO_LOCKS: ReadonlySet<number> = new Set();

/** A system, or one with a new body in it, whose place the picture is of. */
export type Pictured = PlacedSystem | PlacedBody;

/** `subject` as its picture shows it, before it is framed. */
export function pictured(subject: Pictured): SystemContext {
  return "body" in subject
    ? bodyPlace(drawnSystem(subject.system, BODIES_ONLY), subject.body)
    : readable(drawnSystem(subject, SHOWN));
}

/** `system` as the system view would show it, with no exits, handles or locks. */
function drawnSystem(system: PlacedSystem, sceneLayers: typeof SHOWN): SystemContext {
  const { node, details, roll } = system;
  const sources = readSystemSources(node.id, {
    read: () => ({ node, details, roll, neighbours: [] }),
    follows: [],
  });
  return systemContext({
    ...sources,
    geometry: NO_GEOMETRY,
    lockedBodies: NO_LOCKS,
    spreadFleets: [],
    sceneLayers,
  });
}

/**
 * A system drawn still by the system view's own layers, one picture at a time. The layers are kept
 * between pictures, and a picture is drawn again as each piece of its art lands.
 */
export class SystemPicture implements StillMount<Pictured> {
  private readonly cam = new Camera();
  private readonly root = new Container();
  private readonly layers: SystemLayer[] = [];
  /** Marks the new body and its orbit. */
  private readonly marks = new HighlightLayer();
  private shown: { subject: Pictured; frame: StillFrame } | null = null;
  private due = false;

  constructor(private readonly renderer: Renderer) {
    const add = (layer: SystemLayer) => {
      this.layers.push(layer);
      this.root.addChild(layer.container);
    };
    addDrawnLayers(bakeSceneTextures(renderer), (layer) => {
      // The dashed orbit would hide a small body drawn under it.
      if (layer instanceof BodiesLayer) this.root.addChild(this.marks.dragMarks);
      add(layer);
    });
    add(this.marks);
    // After the layers' own, which dress their bodies in the art that landed.
    onTextures(() => this.drawSoon());
    useGameDataStore.subscribe((state, previous) => {
      // Asked for by the first system that has one, so it can land after the picture is drawn.
      if (state.ambientObjects !== previous.ambientObjects) this.drawSoon();
    });
  }

  show(subject: Pictured, frame: StillFrame): void {
    this.shown = { subject, frame };
    this.draw();
  }

  leave(canvas: HTMLCanvasElement): void {
    if (this.shown?.frame.canvas !== canvas) return;
    this.shown = null;
    for (const layer of this.layers) layer.rebuild(EMPTY_SYSTEM_CONTEXT);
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
    const { subject, frame } = this.shown;
    const { width, height } = frame;
    const { ctx, centre, scale } = framed(pictured(subject), width, height);
    this.cam.setViewport(width, height);
    this.cam.easeTo(centre.x, centre.y, scale, 0);
    for (const layer of this.layers) {
      layer.rebuild(ctx);
      layer.onViewport?.(this.cam);
    }
    this.marks.setHighlighted({
      ...NO_HIGHLIGHT,
      selectedBodies: "body" in subject ? [subject.body] : [],
      selectedFleets: [],
    });
    lookThrough(this.root, this.cam);
    drawStill(this.renderer, this.root, frame);
  }
}

/** The one picture of a system, or of a new body's place in one, the windows share. */
export const systemPicture = keptMount((renderer) => new SystemPicture(renderer));
