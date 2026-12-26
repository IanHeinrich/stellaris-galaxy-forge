import { Container, type Renderer } from "pixi.js";
import type { GeometryIntent } from "../../lib/details/orbitIntent";
import { t } from "../../lib/i18n";
import { laneLabel } from "../../lib/names";
import { onTextures } from "../../lib/visual/textures";
import { useDetailsStore } from "../../store/detailsStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import type { EntityRef } from "../../store/inspectorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { applyGeometry } from "../../store/galaxy/systemGeometry";
import { Camera } from "../Camera";
import type { Tip } from "../layers/details/Hover";
import type { Scene } from "../Scene";
import { runEach } from "../mapFailure";
import { bindSystemScene, type SceneView } from "./bindings";
import type { DragStep, HandleRef } from "./drag";
import { fitScale, zoomLimits } from "./camera";
import {
  EMPTY_SYSTEM_CONTEXT,
  selectedBody,
  selectedWormhole,
  systemContext,
  type SystemContext,
} from "./context";
import { documentSubject, readSystemSources, sameSources } from "./sources";
import { groupFleets, zoomStep } from "./fleetGroups";
import { EXIT_REACH_PX } from "./geometry";
import { moveMarks } from "./moveMarks";
import { plateUnder, type SceneTarget } from "./picking";
import { isStructure, STRUCTURE_KINDS } from "./structureKinds";
import { BeltsLayer } from "./layers/BeltsLayer";
import { BodiesLayer } from "./layers/BodiesLayer";
import { ExitsLayer } from "./layers/ExitsLayer";
import { HandlesLayer } from "./layers/HandlesLayer";
import { HighlightLayer } from "./layers/HighlightLayer";
import { LabelsLayer, sceneModels } from "./layers/LabelsLayer";
import { LocksLayer } from "./layers/LocksLayer";
import { NebulaLayer } from "./layers/NebulaLayer";
import { OrbitsLayer } from "./layers/OrbitsLayer";
import { RadiiLayer } from "./layers/RadiiLayer";
import { RolledLayer } from "./layers/RolledLayer";
import { StructuresLayer } from "./layers/StructuresLayer";
import { WormholesLayer } from "./layers/WormholesLayer";
import { NO_HIGHLIGHT, type SceneHighlight, type SystemLayer } from "./layers/SystemLayer";
import { bakeSceneTextures, releaseSceneTextures, type SceneTextures } from "./layers/textures";
import { SystemInteraction, type InteractionScene } from "./SystemInteraction";

/**
 * One system's bodies, orbits, belts, megastructures, starbases, wormholes and hyperlane exits,
 * drawn about its centre with a camera of its own. The host retargets it to the system the scene
 * store shows; nothing here is React state.
 */
export class SystemScene implements Scene, SceneView, InteractionScene {
  readonly cam = new Camera();
  readonly root = new Container();
  private readonly layers: SystemLayer[] = [];
  private readonly labels = new LabelsLayer();
  private readonly highlights = new HighlightLayer();
  private readonly handles = new HandlesLayer();
  private readonly interaction: SystemInteraction;
  /** Null until they are baked. */
  private textures: SceneTextures | null = null;
  /** What the stores give, with no preview: what a drag starts from. */
  private base: SystemContext = EMPTY_SYSTEM_CONTEXT;
  /** `base`, or `base` with the step's preview once a frame has applied it, its fleets ungrouped. */
  private plain: SystemContext = EMPTY_SYSTEM_CONTEXT;
  /** What is drawn: `plain` with its fleets grouped as they overlap at the camera's zoom. */
  private ctx: SystemContext = EMPTY_SYSTEM_CONTEXT;
  /** The zoom step the fleets were last grouped at; null once a model landing makes that stale. */
  private groupedAt: number | null = null;
  /** The fleets drawn have changed since a frame last looked at what the pointer rests on. */
  private regrouped = false;
  /** A drag's last step, shown in place of `base` until it is dropped or the edit lands. */
  private step: DragStep | null = null;
  /** The step was released and sent; it stays until the system's details are replaced. */
  private held = false;
  /** The step changed since a frame last applied it. */
  private stepPending = false;
  private highlight: SceneHighlight = NO_HIGHLIGHT;
  private id: number | null = null;
  /** The scene store's count of systems entered, as it stood when this system was shown. */
  private visit: number | null = null;
  private shown = false;
  /** The page on top of the inspector's stack, whose body or wormhole is ringed when it is this system's. */
  private inspected: EntityRef | null = null;
  private appliedRev = -1;
  private fitPending = false;
  /** The body to centre on once the layout places it; a new visit drops it. */
  private focusPending: number | null = null;
  /** Where the last fit left the camera: still there means nobody has panned or zoomed since. */
  private fitted = { x: NaN, y: NaN, scale: NaN };
  private sizedFor = { width: 0, height: 0 };
  private readonly cleanups: Array<() => void> = [];

  constructor(renderer: Renderer, canvas: HTMLCanvasElement) {
    try {
      const textures = bakeSceneTextures(renderer);
      this.textures = textures;
      this.add(new NebulaLayer(textures.nebula));
      this.add(new OrbitsLayer());
      this.add(new RolledLayer());
      this.add(new BeltsLayer(textures.belt));
      this.add(new ExitsLayer());
      this.add(new RadiiLayer());
      this.add(new BodiesLayer(textures));
      this.add(new StructuresLayer());
      this.add(new WormholesLayer(textures));
      this.add(new LocksLayer());
      this.add(this.handles);
      this.add(this.labels);
      this.add(this.highlights);
      this.interaction = new SystemInteraction(canvas, this.cam, this);
      this.cleanups.push(() => this.deactivate());
      // A star or starbase reaches as far as its model, and fleets keep clear of it.
      this.cleanups.push(
        onTextures((keys) => {
          const models = sceneModels(this.plain);
          if (keys.some((key) => models.has(key))) this.groupedAt = null;
        }),
      );
      this.cleanups.push(bindSystemScene(this));
    } catch (error) {
      this.dispose();
      throw error;
    }
  }

  /**
   * Shows system `id`, fitting the camera to it on a new `visit`. An edit that renumbers the system
   * shown keeps the visit, and the camera where it is, but drops the lane and arrow marked: the
   * neighbours' ids have moved too.
   */
  show(id: number, visit: number): void {
    if (visit !== this.visit) {
      this.visit = visit;
      this.highlight = NO_HIGHLIGHT;
      this.fitPending = true;
      this.focusPending = null;
    } else if (id !== this.id) {
      this.interaction.dropExit();
      const { hover } = this.highlight;
      this.setHighlight({ lane: null, hover: hover?.kind === "exit" ? null : hover });
    }
    this.id = id;
    this.showMove();
    this.refresh();
  }

  activate(): void {
    this.shown = true;
    this.fitPending = true;
    this.base = EMPTY_SYSTEM_CONTEXT;
    this.plain = EMPTY_SYSTEM_CONTEXT;
    this.ctx = EMPTY_SYSTEM_CONTEXT;
    this.setStep(null);
    this.refresh();
    this.drawHighlight();
    this.interaction.activate();
  }

  deactivate(): void {
    this.shown = false;
    this.interaction.deactivate();
    this.setHighlight({ hover: null, lane: null });
    useMapChromeStore.getState().setSceneHint(null);
  }

  /** Lets go of everything, of a scene only partly made too: the layers it opens with join last. */
  dispose(): void {
    const { textures } = this;
    const layers = new Set<SystemLayer>([
      ...this.layers.splice(0),
      this.handles,
      this.labels,
      this.highlights,
    ]);
    runEach([
      ...this.cleanups.splice(0).reverse(),
      ...[...layers].map((layer) => () => layer.destroy()),
      () => this.root.destroy({ children: true }),
      () => textures && releaseSceneTextures(textures),
    ]);
  }

  /** Draws `layer` above the ones before it. */
  private add(layer: SystemLayer): void {
    this.layers.push(layer);
    this.root.addChild(layer.container);
  }

  context(): SystemContext {
    return this.ctx;
  }

  frame(): SystemContext {
    return this.base;
  }

  preview(step: DragStep | null): void {
    this.setStep(step);
    if (step) useMapChromeStore.getState().setSceneHint(step.hint);
    else this.showLane();
  }

  /**
   * Sends `intent` and keeps the preview up: the edit only stales the details, so dropping it now
   * would show the old place until the fresh details land. An edit refused drops it.
   */
  commit(intent: GeometryIntent): void {
    this.held = true;
    const step = this.step;
    this.showLane();
    const drop = () => {
      if (this.held && this.step === step) this.setStep(null);
    };
    applyGeometry(intent).then((applied) => {
      if (!applied) drop();
    }, drop);
  }

  holding(): boolean {
    return this.held && this.step !== null;
  }

  private setStep(step: DragStep | null): void {
    if (step === null && this.step === null) return;
    this.step = step;
    this.held = false;
    this.stepPending = true;
  }

  plateAt(sx: number, sy: number): SceneTarget | null {
    const at = { x: sx, y: sy };
    const structure = plateUnder(this.labels.structurePlates(), this.cam, at);
    if (structure !== null) return structure.target;
    const body = plateUnder(this.labels.plates(), this.cam, at);
    return body === null ? null : { kind: "body", id: body.id };
  }

  markTipAt(target: SceneTarget, sx: number, sy: number): Tip | null {
    if (target.kind === "body") return this.labels.tipAt(target.id, sx, sy);
    const tips = isStructure(target) && STRUCTURE_KINDS[target.kind].tips;
    return tips ? this.labels.structureTipAt(target, sx, sy) : null;
  }

  /** Does nothing while the scene is hidden: showing it reads the stores again. */
  refresh(): void {
    if (!this.shown) return;
    const details = useDetailsStore.getState();
    if (this.id !== null) details.request([this.id]);
    // No fresh details will come to end the hold.
    if (this.holding() && this.id !== null && details.failed.has(this.id)) this.setStep(null);
    const sources = readSystemSources(this.id, documentSubject());
    if (sameSources(sources, this.base)) return;
    // Another system, or its details answered afresh after an edit, undo or reload: a drag's
    // preview was measured on what went.
    const rebased = sources.id !== this.base.id || sources.details !== this.base.details;
    const before = this.ctx.layout.fitRadius;
    this.base = systemContext(sources);
    if (rebased && this.step) {
      this.interaction.cancelDrag();
      this.setStep(null);
    }
    this.apply();
    if (!this.step && this.ctx.layout.fitRadius !== before && this.untouched()) {
      this.fitPending = true;
    }
    if (!this.step || this.held) this.showLane();
  }

  /** Draws `base`, or the step's preview over it. */
  private apply(): void {
    this.stepPending = false;
    const step = this.step;
    const base = this.base;
    if (step) {
      const override = base.geometry.preview(step.intent, base);
      this.plain = systemContext(base, { override, marks: step.marks });
    } else {
      this.plain = base;
    }
    this.group();
    this.draw();
  }

  /** Groups the fleets for the camera's zoom step; whether that changed what is drawn. */
  private group(): boolean {
    const was = this.ctx.structures;
    this.groupedAt = zoomStep(this.cam.scale);
    const structures = groupFleets(this.plain, this.cam.scale, was);
    this.ctx = structures === this.plain.structures ? this.plain : { ...this.plain, structures };
    const changed = structures !== was;
    this.regrouped ||= changed;
    return changed;
  }

  private draw(): void {
    for (const layer of this.layers) layer.rebuild(this.ctx);
    this.selectBody(this.inspected);
    this.appliedRev = -1;
    this.interaction.contextChanged();
  }

  selectBody(top: EntityRef | null): void {
    this.inspected = top;
    this.setHighlight({
      selectedBody: selectedBody(this.ctx, top),
      selectedWormhole: selectedWormhole(this.ctx, top),
    });
  }

  hover(target: SceneTarget | null): void {
    this.setHighlight({ hover: target });
  }

  revealHandles(owner: HandleRef | null): void {
    this.handles.reveal(owner);
  }

  linkBody(id: number | null): void {
    this.setHighlight({ linkedBody: id });
  }

  showMove(): void {
    this.setHighlight(moveMarks(this.id));
  }

  selectLane(neighbour: number | null): void {
    this.setHighlight({ lane: neighbour });
    this.showLane();
  }

  /** Kept while the scene is hidden, and drawn once it is shown. */
  private setHighlight(change: Partial<SceneHighlight>): void {
    this.highlight = { ...this.highlight, ...change };
    if (this.shown) this.drawHighlight();
  }

  private drawHighlight(): void {
    for (const layer of this.layers) layer.setHighlighted?.(this.highlight);
  }

  /** The highlighted lane's two ends and its length in the status bar, while it is highlighted. */
  private showLane(): void {
    const lane = this.ctx.exits.find((exit) => exit.neighbour === this.highlight.lane);
    if (!lane || this.id === null) {
      useMapChromeStore.getState().setSceneHint(null);
      return;
    }
    const here = useGalaxyStore.getState().systemName(this.id);
    useMapChromeStore.getState().setSceneHint(
      t("map.system.lane_hint", {
        lane: laneLabel(here, lane.name),
        length: String(lane.length),
      }),
    );
  }

  /**
   * The scale at which the whole system, its wormholes, hyperlane arrows and their labels included,
   * is in view.
   */
  private fittedScale(): number {
    const { width, height } = this.cam;
    const { innerRadius } = this.ctx.layout;
    const fitRadius = this.ctx.viewRadius;
    const half = Math.min(width, height) / 2;
    const exitsInView = Math.max(half - EXIT_REACH_PX, half / 2) / Math.max(innerRadius, 1);
    return Math.min(fitScale(fitRadius, width, height), exitsInView);
  }

  /** Out to half the fit, in until the largest body fills the view's short side. */
  private limit(scale: number): void {
    const { width, height } = this.cam;
    const { largestDisc } = this.ctx.layout;
    const fitRadius = this.ctx.viewRadius;
    const limits = zoomLimits(fitRadius, width, height, largestDisc);
    this.cam.minScale = Math.min(limits.minScale, scale / 2);
    this.cam.maxScale = Math.max(limits.maxScale, scale);
  }

  fit(): void {
    const scale = this.fittedScale();
    this.limit(scale);
    this.cam.easeTo(0, 0, scale, 0);
    this.fitted = { x: this.cam.x, y: this.cam.y, scale: this.cam.scale };
    this.sizedFor = { width: this.cam.width, height: this.cam.height };
  }

  /** Whether the camera stands where the last fit put it; a resize alone leaves it there. */
  private untouched(): boolean {
    const { x, y, scale } = this.fitted;
    return this.cam.x === x && this.cam.y === y && this.cam.scale === scale;
  }

  fitSelection(): void {
    this.fit();
  }

  focusBody(id: number): void {
    this.focusPending = id;
  }

  /** Centres the camera on the pending body at the scale it has, once the layout places it. */
  private focus(): void {
    if (this.focusPending === null) return;
    const body = this.ctx.id === this.id ? this.ctx.bodyById.get(this.focusPending) : undefined;
    if (body === undefined) return;
    this.focusPending = null;
    this.cam.easeTo(body.placement.x, body.placement.y, this.cam.scale, 0);
  }

  tick(): void {
    this.interaction.follow();
    if (this.stepPending) this.apply();
    const { width, height } = this.cam;
    if (this.fitPending) {
      this.fitPending = false;
      this.fit();
    } else if (width !== this.sizedFor.width || height !== this.sizedFor.height) {
      this.sizedFor = { width, height };
      this.limit(this.fittedScale());
    }
    this.focus();
    if (zoomStep(this.cam.scale) !== this.groupedAt && this.group()) this.draw();
    if (this.cam.rev === this.appliedRev) return;
    this.appliedRev = this.cam.rev;
    for (const layer of this.layers) layer.onViewport?.(this.cam);
    // Once the plates stand where this frame draws them.
    if (this.regrouped) {
      this.regrouped = false;
      this.interaction.regrouped();
    }
  }
}
