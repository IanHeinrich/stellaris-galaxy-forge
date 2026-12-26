import type { BrushTool } from "../../lib/brush/brushTools";
import { flagColor } from "../../lib/brush/flagBrush";
import { flippedShape, rippleRings, type RippleRing } from "../../lib/brush/heightBrush";
import { provisionalIndex } from "../../lib/placement/lanes";
import type { Pair } from "../../lib/geometry/pairs";
import { stampsAlong } from "../../lib/brush/stroke";
import type { Pt } from "../../lib/geometry/pt";
import { NO_HEIGHT_PREVIEW, type HeightPreview } from "../../lib/height";
import { regionIndex } from "../../lib/empires/precursors";
import { newSeed } from "../../lib/random";
import type { Segment } from "../../lib/geometry/segments";
import { copies, type Symmetry } from "../../lib/geometry/symmetry";
import {
  connectStroke,
  cutLanes,
  eraseStroke,
  flagStroke,
  paintStroke,
  spreadStroke,
} from "../../store/editor/brushEdits";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useHeightPreviewStore } from "../../store/editor/heightPreviewStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { sculptHeights } from "../../store/editor/positionEdits";
import {
  effectiveSpacing,
  flagBrush,
  heightBrush,
  spreadBrush,
  useToolStore,
} from "../../store/toolStore";
import {
  BrushStroke,
  strokeLabel,
  type BrushSettings,
  type StrokeResult,
} from "../../lib/brush/brushStroke";
import type { Camera } from "../Camera";
import type { DrawnPositions } from "../drawnPositions";
import type { MapLayer } from "../layers/MapLayer";
import type { BrushOverlay, BrushPreview } from "../layers/highlights/BrushOverlay";
import type { SymmetryGuide } from "../layers/highlights/SymmetryGuide";
import type { Systems } from "../RenderContext";
import type { SystemMove } from "../../generated/SystemMove";
import type { BrushIntent } from "./MapIntent";
import { showGhosts } from "./moveDrag";
import { SettlingPreview } from "./settlingPreview";

function settingsFor(tool: BrushTool, flipped: boolean): BrushSettings {
  const t = useToolStore.getState();
  return {
    tool,
    size: t.size,
    spacing: effectiveSpacing(t.size, t.spacing),
    laneMode: t.laneMode,
    eraseTarget: t.eraseTarget,
    eraseSpecials: t.eraseSpecials,
    symmetry: t.symmetry,
    laneDensity: useMapChromeStore.getState().laneDensity,
    laneIslands: useMapChromeStore.getState().laneIslands,
    height: heightBrush(flipped),
    spread: spreadBrush(flipped),
    flag: flagBrush(flipped),
  };
}

/** Where the brush is: the tool a press there would use, and whether Alt flips it. */
interface BrushAt {
  tool: BrushTool;
  x: number;
  y: number;
  flipped: boolean;
}

/** The rings of the ripple a click at `at` would drop; none for any other brush. */
function ringsAt(at: BrushAt, r: number): RippleRing[] {
  const t = useToolStore.getState();
  if (at.tool !== "height" || t.heightMode !== "ripple") return [];
  return rippleRings(r, flippedShape(t.ripple, at.flipped));
}

/** Whether a stroke of `settings` drops once, where the button is let go: a ripple does. */
function dropsOnce(settings: BrushSettings): boolean {
  return settings.tool === "height" && settings.height.mode === "ripple";
}

/** One frame at 60 Hz, the unit a held stroke's work is measured in, so it runs as fast at any refresh rate. */
const FRAME_MS = 1000 / 60;
/** The most frames one stamp stands for, so a stalled tab doesn't jump the stroke on. */
const MOST_FRAMES = 4;

/** Whether a stroke of `settings` stamps once a frame while held, so holding still keeps working: a spread does. */
function flows(settings: BrushSettings): boolean {
  return settings.tool === "spread";
}

/** Where what a stroke would do draws, `systems` where they draw; a negative id is the stroke's own point. */
function previewOf(result: StrokeResult, systems: Systems): BrushPreview {
  const empty: BrushPreview = {
    points: [],
    lanes: [],
    doomed: [],
    kept: [],
    cut: [],
    swept: [],
    flagged: null,
  };
  const at = (ids: readonly number[]) => ids.flatMap((id) => systems.get(id) ?? []);
  const segments = (pairs: readonly Pair[], end: (id: number) => Pt | undefined) =>
    pairs.flatMap(([a, b]): Segment[] => {
      const p = end(a);
      const q = end(b);
      return p && q ? [{ a: p, b: q }] : [];
    });
  const existing = (id: number) => systems.get(id);
  switch (result.kind) {
    case "paint": {
      const end = (id: number): Pt | undefined =>
        id < 0 ? result.points[provisionalIndex(id)] : systems.get(id);
      return { ...empty, points: result.points, lanes: segments(result.pairs, end) };
    }
    case "erase":
      return { ...empty, doomed: at(result.doomed), kept: at(result.kept) };
    case "cut":
      return { ...empty, cut: segments(result.lanes, existing) };
    case "connect":
      return { ...empty, swept: at(result.swept), lanes: segments(result.pairs, existing) };
    case "flag": {
      const regions = regionIndex(useGameDataStore.getState().precursors);
      return {
        ...empty,
        flagged: { at: at(result.systems), color: flagColor(result.brush, regions) },
      };
    }
    case "height":
    case "move":
      return empty;
  }
}

function send(result: StrokeResult): Promise<boolean> {
  switch (result.kind) {
    case "paint":
      return paintStroke(result.points, result.pairs);
    case "erase":
      return eraseStroke(result.doomed);
    case "cut":
      return cutLanes(result.lanes);
    case "connect":
      return connectStroke(result.pairs);
    case "height":
      return sculptHeights(result.over);
    case "move":
      return spreadStroke(result.over, result.gather);
    case "flag": {
      const { name, remove } = result.brush;
      return name === null ? Promise.resolve(false) : flagStroke(name, result.swept, remove);
    }
  }
}

/**
 * What the brushes ask of the map: the circle at the pointer, one stroke at a time previewed at
 * most once per frame, and the edit it sends on release, whose preview stays until it settles.
 * The height brush previews through the map's height preview, under the resting pointer as well
 * as during a stroke, and a held ripple follows the pointer until it is let go. A spread stroke
 * stamps once a frame, along the way the pointer went or where it rests, and previews the systems
 * it moves where they would stand. A flag stroke rings the systems it changes, and the regions it
 * edits redraw once it lands rather than at each stamp.
 */
export class BrushStrokes implements BrushIntent {
  private stroke: BrushStroke | null = null;
  /** The symmetry the held stroke was begun with, which a change mid-stroke leaves alone. */
  private held: Symmetry | null = null;
  private tool: BrushTool = "paint";
  private flipped = false;
  /** Lays the held ripple afresh where the pointer is now; null for any other stroke. */
  private redrop: (() => BrushStroke) | null = null;
  /** Where and when the held flowing stroke last stamped; null for any other stroke. */
  private flowed: { at: Pt; time: number } | null = null;
  private last: Pt | null = null;
  private at: BrushAt | null = null;
  private frame = 0;
  /** Whether a height edit is on its way, whose preview stays until it lands. */
  private settling = false;
  /** The latest height edit sent, so only its landing takes the preview down. */
  private sent = 0;
  /** Whether moved systems are previewed on the map's layers. */
  private ghosted = false;
  private readonly preview: SettlingPreview;

  constructor(
    private readonly cam: Camera,
    private readonly overlay: BrushOverlay,
    private readonly guide: SymmetryGuide,
    private readonly drawn: DrawnPositions,
    private readonly layers: readonly MapLayer[],
  ) {
    this.preview = new SettlingPreview(() => {
      overlay.setPreview(null);
      this.showMoves([]);
    });
  }

  hoverBrush(tool: BrushTool, x: number, y: number, flipped: boolean): void {
    this.at = { tool, x, y, flipped };
    this.drawCursor();
  }

  /**
   * Draws the circle where the pointer last was, at the current brush size, and its symmetric
   * copies; the height brush also previews what a press there would do.
   */
  drawCursor(): void {
    const at = this.at;
    const r = useToolStore.getState().size / 2;
    this.overlay.setCursor(
      at && {
        tool: at.tool,
        x: at.x,
        y: at.y,
        r,
        flipped: at.flipped,
        symmetry: this.symmetry(),
        rings: ringsAt(at, r),
      },
    );
    if (at?.tool === "height" && !this.stroke) this.requestFrame();
  }

  /** The symmetry guides, in every tool while symmetry is on. */
  drawGuide(): void {
    const symmetry = this.symmetry();
    this.guide.set(copies(symmetry) > 1 ? symmetry : null);
  }

  private symmetry(): Symmetry {
    return this.held ?? useToolStore.getState().symmetry;
  }

  private hold(symmetry: Symmetry | null): void {
    this.held = symmetry;
    this.drawGuide();
    this.drawCursor();
  }

  beginStroke(tool: BrushTool, x: number, y: number, flipped: boolean): void {
    const { systems, grid } = useGalaxyStore.getState();
    const swept = this.drawn.sweptSystems();
    if (!grid || !swept) return;
    this.preview.update();
    this.tool = tool;
    this.flipped = flipped;
    const settings = settingsFor(tool, flipped);
    const seed = newSeed();
    const stroke = () => new BrushStroke(settings, systems, grid, seed, swept);
    this.stroke = stroke();
    this.redrop = dropsOnce(settings) ? stroke : null;
    this.flowed = null;
    this.hold(settings.symmetry);
    this.last = null;
    if (flows(settings)) this.flowed = { at: { x, y }, time: performance.now() };
    this.extendStroke(x, y);
  }

  extendStroke(x: number, y: number): void {
    this.hoverBrush(this.tool, x, y, this.flipped);
    if (!this.stroke) return;
    const next = { x, y };
    if (this.redrop) {
      this.stroke = this.redrop();
      this.stroke.add([next]);
    } else if (!this.flowed) {
      this.stroke.add(stampsAlong(this.last, next, this.stroke.r));
    }
    this.last = next;
    this.requestFrame();
  }

  commitStroke(): void {
    const stroke = this.stroke;
    if (!stroke) return;
    this.stopFrame();
    if (this.flowed) this.flow(stroke);
    this.stroke = null;
    this.redrop = null;
    this.flowed = null;
    this.hold(null);
    const result = stroke.result();
    this.draw(result);
    const sent = send(result);
    if (result.kind === "height") this.settleHeights(sent);
    this.preview.settle(sent);
  }

  cancelStroke(): void {
    this.stroke = null;
    this.redrop = null;
    this.flowed = null;
    this.hold(null);
    this.stopFrame();
    this.preview.drop();
    this.clearHeights();
  }

  endBrush(): void {
    this.at = null;
    this.drawCursor();
    if (!this.stroke && !this.settling) this.clearHeights();
  }

  /**
   * Draws the held stroke, or the height brush's preview under the pointer, on the next frame. A
   * flowing stroke stamps first, and asks for the frame after.
   */
  private requestFrame(): void {
    if (this.frame !== 0) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      const stroke = this.stroke;
      if (!stroke) {
        this.previewHover();
        return;
      }
      if (this.flowed) this.flow(stroke);
      this.draw(stroke.result());
      if (this.flowed) this.requestFrame();
    });
  }

  /**
   * Stamps the held flowing stroke along the way the pointer went since it last stamped, or
   * where it rests, as much as the time since then is worth.
   */
  private flow(stroke: BrushStroke): void {
    const from = this.flowed;
    const to = this.last;
    if (!from || !to) return;
    const now = performance.now();
    const frames = Math.min((now - from.time) / FRAME_MS, MOST_FRAMES);
    if (frames <= 0) return;
    const stamps = stampsAlong(from.at, to, stroke.r);
    stroke.add(stamps.length > 0 ? stamps : [to], frames);
    this.flowed = { at: to, time: now };
  }

  private stopFrame(): void {
    if (this.frame !== 0) cancelAnimationFrame(this.frame);
    this.frame = 0;
  }

  /** Shows what one stamp of the height brush where the pointer rests would do. */
  private previewHover(): void {
    const at = this.at;
    const { systems, grid } = useGalaxyStore.getState();
    if (!at || at.tool !== "height" || this.settling || !grid) return;
    const stroke = new BrushStroke(settingsFor(at.tool, at.flipped), systems, grid, 0, {
      systems,
      grid,
    });
    stroke.add([{ x: at.x, y: at.y }]);
    const result = stroke.result();
    if (result.kind === "height") this.showHeights(result.heights);
  }

  private showHeights(heights: HeightPreview): void {
    useHeightPreviewStore.getState().showBrush(heights);
  }

  private clearHeights(): void {
    this.showHeights(NO_HEIGHT_PREVIEW);
  }

  /**
   * Keeps a height stroke's preview until its edit lands, unless a newer stroke has been sent by
   * then, then previews under the pointer again.
   */
  private settleHeights(sent: Promise<boolean>): void {
    const mine = ++this.sent;
    this.settling = true;
    void sent.finally(() => {
      if (mine !== this.sent) return;
      this.settling = false;
      if (this.stroke) return;
      this.clearHeights();
      this.drawCursor();
    });
  }

  /** Previews moved systems where they would stand; none takes the preview down. */
  private showMoves(moves: readonly SystemMove[]): void {
    if (moves.length === 0 && !this.ghosted) return;
    this.ghosted = moves.length > 0;
    const ghosts = moves.map((m) => ({ id: m.system, x: m.x, y: m.y }));
    showGhosts(this.layers, this.drawn, ghosts);
  }

  private draw(result: StrokeResult): void {
    if (result.kind === "height") this.showHeights(result.heights);
    if (result.kind === "move") this.showMoves(result.moves);
    const drawn = this.drawn.sweptSystems()?.systems ?? useGalaxyStore.getState().systems;
    this.overlay.setPreview(previewOf(result, drawn));
    const at = this.at;
    if (!at) {
      this.preview.update();
      return;
    }
    const p = this.cam.worldToScreen(at.x, at.y);
    this.preview.update({ x: p.x, y: p.y, title: strokeLabel(result), lines: [] });
  }
}
