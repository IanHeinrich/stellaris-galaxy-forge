import { Container, type Renderer } from "pixi.js";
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
import { fitScale } from "../camera";
import { EMPTY_SYSTEM_CONTEXT, systemContext, type SystemContext } from "../context";
import { addDrawnLayers } from "../drawnLayers";
import type { SystemLayer } from "../layers/SystemLayer";
import { bakeSceneTextures } from "../layers/textures";
import { readSystemSources } from "../sources";
import { enlarged } from "./enlarge";

/** A picture is of what stands in the system, whatever the map's own switches say. */
const SHOWN: Readonly<Record<SceneLayerId, boolean>> = Object.freeze({
  labels: false,
  details: false,
  nebulae: false,
  bypasses: true,
  orbitRadii: false,
  megastructures: true,
});
const NO_LOCKS: ReadonlySet<number> = new Set();

/** `system` as the system view would show it, with no exits, handles or locks. */
export function pictured(system: PlacedSystem): SystemContext {
  const { node, details, roll } = system;
  const sources = readSystemSources(node.id, {
    read: () => ({ node, details, roll, neighbours: [] }),
    follows: [],
  });
  return systemContext({
    ...sources,
    geometry: NO_GEOMETRY,
    lockedBodies: NO_LOCKS,
    sceneLayers: SHOWN,
  });
}

/**
 * A system drawn still by the system view's own layers, one picture at a time. The layers are kept
 * between pictures, and a picture is drawn again as each piece of its art lands.
 */
export class SystemPicture implements StillMount<PlacedSystem> {
  private readonly cam = new Camera();
  private readonly root = new Container();
  private readonly layers: SystemLayer[] = [];
  private shown: { system: PlacedSystem; frame: StillFrame } | null = null;
  private due = false;

  constructor(private readonly renderer: Renderer) {
    addDrawnLayers(bakeSceneTextures(renderer), (layer) => {
      this.layers.push(layer);
      this.root.addChild(layer.container);
    });
    // After the layers' own, which dress their bodies in the art that landed.
    onTextures(() => this.drawSoon());
    useGameDataStore.subscribe((state, previous) => {
      // Asked for by the first system that has one, so it can land after the picture is drawn.
      if (state.ambientObjects !== previous.ambientObjects) this.drawSoon();
    });
  }

  show(system: PlacedSystem, frame: StillFrame): void {
    this.shown = { system, frame };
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
    const { system, frame } = this.shown;
    const { width, height } = frame;
    const ctx = pictured(system);
    this.cam.setViewport(width, height);
    this.cam.easeTo(0, 0, fitScale(ctx.viewRadius, width, height), 0);
    const drawn = enlarged(ctx, this.cam.scale);
    for (const layer of this.layers) {
      layer.rebuild(drawn);
      layer.onViewport?.(this.cam);
    }
    lookThrough(this.root, this.cam);
    drawStill(this.renderer, this.root, frame);
  }
}

/** The one picture of a system the windows share. */
export const systemPicture = keptMount((renderer) => new SystemPicture(renderer));
