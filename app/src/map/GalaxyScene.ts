import { Container, type Renderer } from "pixi.js";
import { documentCapabilities } from "../lib/capabilities";
import { NO_HEIGHT_PREVIEW, type HeightPreview } from "../lib/height";
import { useEditorStore } from "../store/editorStore";
import { useFileSessionStore } from "../store/fileSessionStore";
import { Camera } from "./Camera";
import { DrawnPositions, type DrawnChange } from "./drawnPositions";
import { InteractionController } from "./interaction/InteractionController";
import { HighlightsLayer } from "./layers/HighlightsLayer";
import type { MapLayer } from "./layers/MapLayer";
import { layersFor } from "./layers/registry";
import { runEach } from "./mapFailure";
import { EMPTY_CONTEXT, renderContext, sameContext, type RenderContext } from "./RenderContext";
import type { Scene } from "./Scene";
import { selectionFrame, type Frame } from "./selectionFrame";
import { bindViewState, dressLayers, type MapView } from "./viewState";

const FOCUS_SCALE = 4;
const FOCUS_MS = 350;

/**
 * Owns the galaxy's camera, its root container and the layers. It assembles the `RenderContext`
 * the layers draw from and passes the stores' view state to them; pointer editing belongs to the
 * InteractionController. Nothing here is React state.
 */
export class GalaxyScene implements Scene, MapView {
  readonly cam = new Camera();
  /** Where every system draws, which the layers and the InteractionController all read. */
  readonly drawn = new DrawnPositions(this.cam);
  /** Mutated in place, never replaced: the InteractionController holds this same array. */
  readonly layers: MapLayer[] = [];
  /** Outside the capability-driven set: the InteractionController holds this one instance. */
  readonly highlights = new HighlightsLayer(this.drawn);
  readonly root = new Container();
  private readonly interaction: InteractionController;
  private readonly cleanups: Array<() => void> = [];
  private ctx: RenderContext = EMPTY_CONTEXT;
  private appliedRev = -1;
  /** The height preview the stores hold, which the next frame shows. */
  private wantedPreview: HeightPreview = NO_HEIGHT_PREVIEW;

  constructor(
    private readonly renderer: Renderer,
    canvas: HTMLCanvasElement,
  ) {
    try {
      this.syncLayers();
      this.cam.setViewport(renderer.width, renderer.height);

      this.rebuild();
      this.fit();
      this.interaction = new InteractionController(
        canvas,
        this.cam,
        this.highlights,
        this.layers,
        this.drawn,
        this.root,
      );
      this.cleanups.push(() => this.interaction.dispose());
      const redraw = (change: DrawnChange) => {
        for (const layer of this.layers) layer.onDrawn?.(change);
      };
      this.cleanups.push(this.drawn.onChange(redraw), this.drawn.onDrag(redraw));
      this.cleanups.push(bindViewState(this));
    } catch (error) {
      this.dispose();
      throw error;
    }
  }

  activate(): void {
    this.interaction.activate();
    this.invalidate();
  }

  deactivate(): void {
    this.interaction.deactivate();
  }

  panKeys(held: boolean): void {
    this.interaction.panKeys(held);
  }

  /** Lets go of everything, of a scene only partly made too: the highlights join the layers last. */
  dispose(): void {
    const layers = new Set([...this.layers.splice(0), this.highlights]);
    runEach([
      ...this.cleanups.splice(0),
      ...[...layers].map((layer) => () => layer.destroy()),
      () => this.drawn.front.destroy(),
      () => this.root.destroy(),
    ]);
  }

  /** Instantiates the layers the open document can answer for, leaving the set alone when it stands. */
  syncLayers(): void {
    const entries = layersFor(documentCapabilities(useFileSessionStore.getState()));
    const wanted = [...entries.map((entry) => entry.id), this.highlights.id].join(" ");
    if (wanted === this.layers.map((layer) => layer.id).join(" ")) return;
    for (const layer of this.layers.splice(0)) {
      if (layer !== this.highlights) layer.destroy();
    }
    for (const entry of entries) {
      const layer = entry.create(this.renderer, this.drawn);
      this.layers.push(layer);
      this.root.addChild(layer.container);
    }
    for (const layer of this.layers) if (layer.overlay) this.root.addChild(layer.overlay);
    this.layers.push(this.highlights);
    this.root.addChild(this.highlights.container, this.drawn.front.layer);
    for (const layer of this.layers) layer.rebuild(this.ctx);
    dressLayers(this);
  }

  /** Re-reads the stores and hands the layers the new context, unless nothing they draw moved. */
  refreshContext(): void {
    const next = renderContext();
    if (sameContext(next, this.ctx)) return;
    this.ctx = next;
    for (const layer of this.layers) layer.rebuild(next);
    this.invalidate();
  }

  rebuild(): void {
    this.ctx = renderContext();
    this.syncLayers();
    for (const layer of this.layers) layer.rebuild(this.ctx);
  }

  fit(): void {
    if (this.ctx.radius === 0) return;
    this.cam.fit(this.ctx.radius, this.renderer.width, this.renderer.height);
    this.invalidate();
  }

  /** Leans the plane, lifting each system by its height. */
  setTilt(degrees: number): void {
    this.drawn.setTilt(degrees);
  }

  /** Shows `preview` from the next frame, however many times it changes before then. */
  previewHeights(preview: HeightPreview): void {
    this.wantedPreview = preview;
  }

  /** Makes the next tick hand the camera to the layers again. */
  invalidate(): void {
    this.appliedRev = -1;
  }

  /** Frames what Shift+F frames with the margin of the galaxy fit, or the galaxy when nothing is selected. */
  fitSelection(): void {
    const { selection, selectedNebula } = useEditorStore.getState();
    const nebula = selectedNebula === null ? undefined : this.ctx.nebulae[selectedNebula];
    const frame = selectionFrame(this.ctx.systems, selection, nebula, (s) => this.drawn.y(s));
    if (frame) this.easeToFrame(frame);
    else this.fit();
  }

  frameSystems(ids: readonly number[]): void {
    const frame = selectionFrame(this.ctx.systems, ids, undefined, (s) => this.drawn.y(s));
    if (frame) this.easeToFrame(frame);
  }

  private easeToFrame({ minX, minY, maxX, maxY }: Frame): void {
    const { width, height } = this.renderer;
    const scale = Math.min(
      this.cam.fitScale((maxX - minX) / 2, width, width),
      this.cam.fitScale(((maxY - minY) * this.cam.squash) / 2, height, height),
      FOCUS_SCALE,
    );
    this.cam.easeTo((minX + maxX) / 2, (minY + maxY) / 2, scale, FOCUS_MS);
  }

  focusOn(id: number): void {
    const s = this.ctx.systems.get(id);
    if (!s) return;
    this.cam.easeTo(s.x, this.drawn.y(s), Math.max(this.cam.scale, FOCUS_SCALE), FOCUS_MS);
  }

  panTo(x: number, y: number): void {
    this.cam.easeTo(x, y, this.cam.scale, FOCUS_MS);
  }

  tick(): void {
    this.interaction.tick();
    this.drawn.setPreview(this.wantedPreview);
    if (this.cam.rev !== this.appliedRev) {
      this.appliedRev = this.cam.rev;
      for (const layer of this.layers) layer.onViewport(this.cam, this.ctx);
    }
    // The highlights lowest, so a ghost's ring doesn't cut through its own name.
    this.drawn.front.settle(this.highlights.container);
  }
}
