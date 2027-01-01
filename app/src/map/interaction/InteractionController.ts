import type { Container } from "pixi.js";
import { shallow } from "zustand/shallow";
import type { BrushTool } from "../../lib/brush/brushTools";
import type { Pt } from "../../lib/geometry/pt";
import { isEditableTarget, modalDialogOpen } from "../../lib/keys";
import type { Tool } from "../../lib/tools";
import { useEditorStore } from "../../store/editorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { currentBarMode } from "../../store/sceneStore";
import { getPaintLayer } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { heightBrush, toolAllowed, useToolStore } from "../../store/toolStore";
import type { Camera } from "../Camera";
import type { DrawnPositions } from "../drawnPositions";
import type { HighlightsLayer } from "../layers/HighlightsLayer";
import type { MapLayer } from "../layers/MapLayer";
import {
  pickEdge,
  pickFeZone,
  pickNebula,
  pickPrevented,
  pickRotate,
  pickSystem,
  snapTarget,
} from "../picking";
import type { MapEdge } from "../picking/edges";
import { PickIndex } from "../picking/pickIndex";
import { pickShape } from "../picking/shapeHandles";
import { trackGalaxy } from "../picking/trackGalaxy";
import { rotateGizmo } from "../rotateGizmo";
import { BrushModel } from "./BrushModel";
import { BrushStrokes } from "./brushStrokes";
import { GestureModel } from "./GestureModel";
import { GestureReporter } from "./gesture";
import type {
  BrushIntent,
  InputKind,
  MapInput,
  MapModel,
  SelectIntent,
  ShapeIntent,
  TerritoryIntent,
} from "./MapIntent";
import { MarkClick } from "./markClick";
import { MarkStrokes } from "./markStrokes";
import { PointerBridge } from "./pointerBridge";
import { territoryAt } from "../picking/territoryAt";
import { PointerTips } from "./PointerTips";
import { SelectEdits } from "./selectEdits";
import { ShapeDrags } from "./shapeDrags";
import { ShapeModel } from "./ShapeModel";
import { TerritoryModel } from "./TerritoryModel";

const editor = () => useEditorStore.getState();

type Models = Record<Tool, MapModel>;

/**
 * One control model per tool, each over what it asks of the map; the brushes read the erase
 * target at the press, and the Shape tool whether Alt erases, as it does where the Erase brush
 * works.
 */
function models(
  select: SelectIntent,
  strokes: BrushIntent,
  shapes: ShapeIntent,
  marks: TerritoryIntent,
): Models {
  const eraseTarget = () => useToolStore.getState().eraseTarget;
  const brush = (tool: BrushTool) => new BrushModel(tool, strokes, eraseTarget);
  return {
    select: new GestureModel(select),
    paint: brush("paint"),
    erase: brush("erase"),
    connect: brush("connect"),
    cut: brush("cut"),
    height: brush("height"),
    spread: brush("spread"),
    flag: brush("flag"),
    shape: new ShapeModel(shapes, () => toolAllowed("erase", currentBarMode())),
    territory: new TerritoryModel(marks),
  };
}

/**
 * What each tool reads under the pointer: Select everything the map shows, the Shape tool the
 * pending shape, the Territory tool the system, and a brush nothing, since it reads only where the
 * pointer is.
 */
type Picks = "map" | "shape" | "system" | "nothing";

const PICKS: Record<Tool, Picks> = {
  select: "map",
  paint: "nothing",
  erase: "nothing",
  connect: "nothing",
  cut: "nothing",
  height: "nothing",
  spread: "nothing",
  flag: "nothing",
  shape: "shape",
  territory: "system",
};

/**
 * Ticks from a change to when the pointer looks again at what it is over: the first draws the
 * change, and what is under the pointer is found as it was last drawn.
 */
const LOOK_TICKS = 2;

/**
 * Turns the canvas's pointer events into `MapInput`, feeds them to the active tool's model
 * (ADRs 0003 and 0005), and shows what the pointer rests on.
 */
export class InteractionController {
  private readonly models: Models;
  private readonly select: SelectEdits;
  private readonly brushes: BrushStrokes;
  private readonly shapes: ShapeDrags;
  private tool: Tool = "select";
  private model: MapModel;
  /** The height brush's options as they were last drawn. */
  private height = heightBrush(false);
  /** The pointer in pick space, where systems and lanes are found as they draw; rewritten per pick. */
  private readonly pickAt: Pt = { x: 0, y: 0 };
  private readonly pointer: PointerBridge<MapInput>;
  private readonly tips: PointerTips;
  private readonly click: MarkClick;
  /** Whether a pan or a drag has gone on since the last tick. */
  private wasGoing = false;
  /** The ticks left before the pointer looks again; 0 for none due. */
  private lookIn = 0;
  /** The camera's revision at the last tick. */
  private rev = -1;
  private hoverEdge: MapEdge | null = null;
  /** The last move over the canvas, so Alt going down or up can be replayed there. */
  private lastMove: MapInput | null = null;
  private readonly gesture = new GestureReporter();
  /** The pointer in world units, rewritten per event rather than allocated. */
  private readonly at: Pt = { x: 0, y: 0 };
  private readonly index: PickIndex;
  private readonly cleanups: Array<() => void> = [];
  /** The key listeners, which only the active scene's controller holds, as it holds the pointer. */
  private readonly keyListeners: Array<() => void> = [];

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly cam: Camera,
    private readonly highlights: HighlightsLayer,
    private readonly layers: readonly MapLayer[],
    private readonly drawn: DrawnPositions,
    root: Container,
  ) {
    this.tips = new PointerTips(root, layers, cam, drawn);
    this.click = new MarkClick(this.tips);
    this.index = new PickIndex(drawn);
    this.brushes = new BrushStrokes(cam, highlights.brush, highlights.guide, drawn);
    this.shapes = new ShapeDrags(cam, highlights.shape, drawn);
    this.select = new SelectEdits(cam, highlights, drawn, this.gesture, () => this.hover(null));
    const marks = new MarkStrokes(cam, drawn);
    this.models = models(this.select, this.brushes, this.shapes, marks);
    this.model = this.models.select;
    this.pointer = new PointerBridge(
      canvas,
      cam,
      (kind, e) => this.input(kind, e),
      {
        handle: (input) => {
          // First, so what the tool says of the same point stands over it.
          if (input.kind === "move" && !this.going()) this.look(input);
          const free = this.tool === "select" && !this.going();
          if (!this.click.takes(input, free)) this.model.handle(input);
          return "consumed";
        },
        cursor: () => this.model.cursor() || this.tips.cursor(),
        busy: () => this.model.busy(),
      },
      {
        pressed: (input) => this.select.pressed(input),
        moved: (input) => this.moved(input),
        released: () => this.select.released(),
        left: () => {
          this.lastMove = null;
          this.hover(null);
          if (!this.model.busy()) this.model.leave?.();
        },
        rest: () => {
          this.hover(null);
          this.model.leave?.();
        },
        remeasure: (input) => this.remeasure(input),
      },
    );

    try {
      this.tool = useToolStore.getState().tool;
      this.model = this.models[this.tool];
      this.activate();
      this.brushes.drawGuide();
      this.followStores();
    } catch (error) {
      this.dispose();
      throw error;
    }
  }

  private followStores(): void {
    this.cleanups.push(trackGalaxy(this.index));
    this.cleanups.push(this.shapes.watch());
    this.cleanups.push(
      useGalaxyStore.subscribe((state, previous) => {
        if (state.galaxy !== previous.galaxy) this.cancelDrag();
        if (state.version !== previous.version) this.lookIn = LOOK_TICKS;
      }),
    );
    this.cleanups.push(
      this.drawn.onChange(({ moved, leaned }) => {
        if (leaned) this.index.build(useGalaxyStore.getState().systems);
        else this.index.moved(moved);
        this.lookIn = LOOK_TICKS;
      }),
      useToolStore.subscribe((state, previous) => {
        if (state.tool !== previous.tool) this.swapModel(state.tool);
        if (state.symmetry !== previous.symmetry) this.brushes.drawGuide();
        const height = heightBrush(false);
        const heightChanged = !shallow(height, this.height);
        this.height = height;
        if (state.size !== previous.size || state.symmetry !== previous.symmetry || heightChanged) {
          this.brushes.drawCursor();
        }
      }),
    );
  }

  /** Drops whatever the outgoing model had half done before the next one takes the pointer. */
  private swapModel(tool: Tool): void {
    this.dropDrag();
    this.hover(null);
    this.tool = tool;
    this.model = this.models[tool];
    this.pointer.showCursor();
  }

  private dropDrag(): void {
    this.pointer.drop();
    this.click.drop();
    this.select.released();
    this.model.reset();
  }

  /** Drops the drag with the pointer still over the canvas, so the cursor follows. */
  private cancelDrag(): void {
    this.dropDrag();
    this.pointer.showCursor();
  }

  activate(): void {
    if (this.pointer.bound) return;
    this.pointer.bind();
    this.bindKeyboard();
  }

  /** Keeps a drag under the pointer when the camera moved without it. */
  follow(): void {
    this.pointer.follow();
  }

  /** Runs each frame, before the layers are drawn for the camera. */
  tick(): void {
    this.follow();
    if (this.going()) {
      if (!this.wasGoing) this.leaveBe();
      return;
    }
    if (this.wasGoing || this.rev !== this.cam.rev) this.lookIn = LOOK_TICKS;
    if (this.rev !== this.cam.rev && this.lastMove && PICKS[this.tool] === "map") {
      const { x, y } = this.cam.screenToWorld(this.lastMove.sx, this.lastMove.sy, this.at);
      this.setHoverPoint({ x, y });
    }
    this.wasGoing = false;
    this.rev = this.cam.rev;
    if (this.tips.dropGone(() => this.starUnder())) {
      this.pointer.showCursor();
      this.lookIn = LOOK_TICKS;
    }
    this.tips.lookAtGround();
    // A button held keeps the look waiting, or its release would leave the pointer on nothing.
    if (this.lookIn > 0 && !this.model.busy() && --this.lookIn === 0) this.lookAgain();
  }

  /** Whether the map pans, or a press has become a drag: nothing answers the pointer meanwhile. */
  private going(): boolean {
    return this.pointer.panned || this.model.dragging();
  }

  /** The pointer finds what it is over now, without having moved. */
  private lookAgain(): void {
    if (this.lastMove) this.pointer.move(this.remeasure(this.lastMove));
  }

  /** Nothing answers the pointer until what is going on has ended. */
  private leaveBe(): void {
    this.wasGoing = true;
    this.hover(null);
  }

  private look(input: MapInput): void {
    const select = PICKS[this.tool] === "map";
    this.tips.look(input.sx, input.sy, select ? input.system : null, select);
  }

  /** The system whose star is under the last move. */
  private starUnder(): number | null {
    const last = this.lastMove;
    return last && this.pickSystem(this.cam.screenToWorld(last.sx, last.sy, this.at)).system;
  }

  /** The pan keys are held, or not: the map pans under a resting pointer as the middle button pans it. */
  panKeys(held: boolean): void {
    if (!this.pointer.holdKeys(held) || held || this.model.busy()) return;
    if (this.lastMove) this.pointer.move(this.remeasure(this.lastMove));
  }

  deactivate(): void {
    this.unbind();
    this.dropDrag();
    this.brushes.cancelStroke();
    this.hover(null);
    this.lastMove = null;
    this.canvas.style.cursor = "";
  }

  private unbind(): void {
    this.pointer.unbind();
    for (const off of this.keyListeners.splice(0)) off();
  }

  dispose(): void {
    this.deactivate();
    for (const c of this.cleanups.splice(0)) c();
    this.gesture.dispose();
  }

  private input(kind: InputKind, e: PointerEvent): MapInput {
    return this.remeasure({
      kind,
      sx: e.offsetX,
      sy: e.offsetY,
      wx: 0,
      wy: 0,
      button: e.button,
      shift: e.shiftKey,
      ctrl: e.ctrlKey || e.metaKey,
      alt: e.altKey,
      time: e.timeStamp,
      selection: [],
      system: null,
      zone: null,
      edge: null,
      midpointHit: false,
      feZone: null,
      snap: null,
      nebula: null,
      shape: null,
      prevented: null,
      territory: null,
      rotate: null,
    });
  }

  /** `input` at its screen point under the camera as it stands now, with the selection and picks read again. */
  private remeasure(input: MapInput): MapInput {
    const w = this.cam.screenToWorld(input.sx, input.sy, this.at);
    const moved = { ...input, wx: w.x, wy: w.y, selection: editor().selection };
    switch (PICKS[this.tool]) {
      case "map":
        return this.pick(moved, w);
      case "shape":
        return { ...moved, shape: pickShape(useToolStore.getState().pendingShape, this.cam, w) };
      case "system":
        return { ...moved, system: this.pickSystem(w).system };
      case "nothing":
        return moved;
    }
  }

  /**
   * What is under the pointer: systems and lanes where they draw, zones and nebulae on the plane,
   * and a multi-selection's pivot and rotate handle on the screen.
   */
  private pick(input: MapInput, w: Pt): MapInput {
    const { systems, nebulae } = useGalaxyStore.getState();
    const gizmo = rotateGizmo(systems, editor(), this.cam, this.drawn.at);
    const grid = this.drawn.pickGrid();
    const at = this.drawn.toPick(w, this.pickAt);
    const picked = this.pickSystem(w);
    const system = picked.system;
    const layers = useMapChromeStore.getState().layers;
    const zones = layers.feZones && getPaintLayer();
    const { edge, midpointHit } =
      system === null
        ? pickEdge(this.index, this.cam, at, this.hoverEdge, zones)
        : { edge: null, midpointHit: false };
    const feZone =
      zones && system === null && edge === null ? pickFeZone(this.index, this.cam, w) : null;
    const nebula =
      layers.nebulae && system === null && edge === null && feZone === null
        ? pickNebula(nebulae, this.cam, w, editor().selectedNebula)
        : null;
    const rightClick = input.kind === "down" && input.button === 2;
    const prevented =
      rightClick && system === null && edge === null
        ? pickPrevented(systems, this.cam, at, this.drawn.pickAt)
        : null;
    return {
      ...input,
      system,
      zone: system === null ? (feZone?.zone ?? null) : picked.zone,
      edge,
      midpointHit,
      feZone,
      snap:
        this.select.laneFrom === null || !grid
          ? null
          : snapTarget({
              grid,
              index: this.index,
              systems,
              cam: this.cam,
              at,
              plane: w,
              from: this.select.laneFrom,
              zones,
            }),
      nebula,
      prevented,
      territory: rightClick ? territoryAt(this.layers, w) : null,
      rotate: pickRotate(gizmo, this.cam, input.sx, input.sy),
    };
  }

  private pickSystem(w: Pt): ReturnType<typeof pickSystem> {
    const grid = this.drawn.pickGrid();
    const at = this.drawn.toPick(w, this.pickAt);
    return grid ? pickSystem(grid, this.cam, at) : { system: null, zone: null };
  }

  /** What the pointer rests on, or nothing while it pans or drags. */
  private hover(input: MapInput | null): void {
    const edge = input?.edge ?? null;
    this.hoverEdge = edge;
    editor().setHover(input?.system ?? null);
    if (!input) this.tips.clear();
    this.highlights.setHoverEdge(edge);
    this.highlights.laneDrag.setHoverFeZone(input?.feZone?.anchor ?? null);
    this.highlights.laneDrag.setPortHot(input?.zone === "port");
    this.setHoverPoint(input && { x: input.wx, y: input.wy });
    this.tips.lookAtGround();
    this.gesture.hover(edge !== null);
  }

  private setHoverPoint(at: Pt | null): void {
    for (const layer of this.layers) layer.setHoverPoint?.(at);
  }

  private moved(input: MapInput): void {
    this.lastMove = input;
    if (this.going()) this.leaveBe();
    else if (PICKS[this.tool] === "map") this.hover(input);
  }

  private bindKeyboard(): void {
    const down = (e: KeyboardEvent) => {
      if (e.key === "Alt") this.altChanged(true);
      if (e.key !== "Escape" || isEditableTarget(e.target) || modalDialogOpen()) return;
      if (this.model.busy() || this.click.held || this.pointer.panning)
        e.stopImmediatePropagation();
      this.cancelDrag();
    };
    const up = (e: KeyboardEvent) => {
      if (e.key === "Alt") this.altChanged(false);
    };
    // The pointer's release may never reach a window that lost focus mid-drag.
    const blur = () => this.cancelDrag();
    window.addEventListener("keydown", down, { capture: true });
    window.addEventListener("keyup", up, { capture: true });
    window.addEventListener("blur", blur);
    this.keyListeners.push(() => {
      window.removeEventListener("keydown", down, { capture: true });
      window.removeEventListener("keyup", up, { capture: true });
      window.removeEventListener("blur", blur);
    });
  }

  /** Alt went down or up with the pointer still: the model sees the move again under it. */
  private altChanged(alt: boolean): void {
    const last = this.lastMove;
    if (!last || last.alt === alt || this.model.busy()) return;
    this.lastMove = { ...last, alt };
    this.pointer.move(this.remeasure(this.lastMove));
  }
}
