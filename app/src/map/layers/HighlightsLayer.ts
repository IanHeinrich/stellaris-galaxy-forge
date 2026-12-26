import { Container, Graphics, GraphicsContext } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { LaneRef } from "../../store/editorStore";
import type { AddSystemPreview } from "../../store/mapChromeStore";
import type { Camera } from "../Camera";
import type { MapEdge } from "../picking/edges";
import { portCapable as portsAt } from "../../lib/visual/labels";
import type { Pt } from "../../lib/geometry/pt";
import { ghostLaneSegments } from "../moveGhosts";
import type { FeZonePreview } from "../feZonePreview";
import type { NebulaPreview } from "../nebulaPreview";
import { EMPTY_CONTEXT, type RenderContext, type Systems } from "../RenderContext";
import { DrawnPositions, movedAny, type DrawnChange } from "../drawnPositions";
import {
  ACCENT_COLOR,
  ALLOWED_COLOR,
  CAUTION_COLOR,
  MATCHED_COLOR,
  PREPARE_COLOR,
  RING_RADIUS,
  SEARCHED_COLOR,
} from "../../lib/visual/style";
import { mapExtent, mapReach } from "../../lib/guides";
import { AddSystemMark } from "./highlights/AddSystemMark";
import { BrushOverlay } from "./highlights/BrushOverlay";
import { dashedCircle } from "./dashes";
import { EdgeOverlay } from "./highlights/EdgeOverlay";
import { FeZoneDragOverlay } from "./highlights/FeZoneDragOverlay";
import { LaneDragOverlay } from "./highlights/LaneDragOverlay";
import { NebulaGhost } from "./highlights/NebulaGhost";
import { placeAt } from "./highlights/placeAt";
import { type RingAt, RingBatch, type RingSpec } from "./highlights/RingBatch";
import { RotateHandle } from "./highlights/RotateHandle";
import { ShapeOverlay } from "./highlights/ShapeOverlay";
import { SymmetryGuide } from "./highlights/SymmetryGuide";
import { markerScale, type MapLayer } from "./MapLayer";
import { type RingsRound, SystemRings } from "./SystemRings";

const SELECTION: RingSpec = {
  color: ACCENT_COLOR,
  radius: RING_RADIUS.selection,
  width: 2,
  alpha: 1,
};
const HOVER = { color: 0xffffff, radius: RING_RADIUS.hover, width: 1.5, alpha: 0.6 };
const GHOST = { color: ACCENT_COLOR, radius: RING_RADIUS.selection, width: 2, alpha: 1 };
/** Systems using the initializer the browser is highlighting: muted, distinct from selection and hover. */
const MATCHED = { color: MATCHED_COLOR, radius: RING_RADIUS.target, width: 2, alpha: 0.6 };
/** Systems of the Prepare row the pointer is on. */
const PREPARE = { color: PREPARE_COLOR, radius: RING_RADIUS.target, width: 2, alpha: 0.85 };
/** Systems the search palette's query locates, while it holds one. */
const SEARCHED = { color: SEARCHED_COLOR, radius: RING_RADIUS.searched, width: 2.5, alpha: 1 };
/** Systems a nebula drag would take in, and those it would let go. */
const JOINING = { color: ALLOWED_COLOR, radius: RING_RADIUS.joining, width: 2, alpha: 0.85 };
const LEAVING = { color: CAUTION_COLOR, radius: RING_RADIUS.joining, width: 2, alpha: 0.85 };
const SYSTEM_RINGS = {
  matchedRings: MATCHED,
  searchedRings: SEARCHED,
  preparedRings: PREPARE,
  joiningRings: JOINING,
  leavingRings: LEAVING,
};
const GHOST_LANE = { color: ACCENT_COLOR, alpha: 0.9 };
const MARQUEE = { color: ACCENT_COLOR, strokeAlpha: 0.9, fillAlpha: 0.08 };
const ORIGIN_MARK = { color: 0xffffff, alpha: 0.3, armPx: 7 };
/** The system planets were cut from, until they are pasted: dashed, past the selection ring. */
const CUT_SOURCE = { color: ACCENT_COLOR, radius: RING_RADIUS.target, width: 1.5, alpha: 0.9 };
const CUT_SOURCE_DASHES = 16;
/** "Keep stars outside": the galaxy's core radius, as thin and faint as the origin mark. */
const CORE_RING = { color: ORIGIN_MARK.color, alpha: ORIGIN_MARK.alpha };
/** The plus on a system added this session: where it sits from the star's centre, and its arm, in marker units. */
const ADDED = { color: ALLOWED_COLOR, alpha: 0.6, x: 7, y: -7, arm: 2 };

/** A world-space rectangle with `x0 <= x1` and `y0 <= y1`. */
export interface WorldRect {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

function ring(spec: RingSpec): Graphics {
  const g = new Graphics();
  g.circle(0, 0, spec.radius).stroke({ color: spec.color, width: spec.width, alpha: spec.alpha });
  g.visible = false;
  return g;
}

function dashedRing(spec: RingSpec, dashes: number): Graphics {
  const g = new Graphics({ label: "cutSource" });
  dashedCircle(g, 0, 0, spec.radius, dashes);
  g.stroke({ color: spec.color, width: spec.width, alpha: spec.alpha });
  g.visible = false;
  return g;
}

/** The galaxy origin: a reference point for a document whose canvas may be empty. */
function originCross(): Graphics {
  const g = new Graphics();
  const a = ORIGIN_MARK.armPx;
  g.moveTo(-a, 0).lineTo(a, 0).moveTo(0, -a).lineTo(0, a);
  g.stroke({ color: ORIGIN_MARK.color, width: 1, alpha: ORIGIN_MARK.alpha });
  return g;
}

function addedPlus(): GraphicsContext {
  const { color, alpha, x, y, arm } = ADDED;
  return new GraphicsContext()
    .moveTo(x - arm, y)
    .lineTo(x + arm, y)
    .moveTo(x, y - arm)
    .lineTo(x, y + arm)
    .stroke({ color, width: 1, alpha });
}

function touches(d: GalaxyDelta, ids: ReadonlySet<number>): boolean {
  if (ids.size === 0) return false;
  return d.systems.some((s) => ids.has(s.id)) || (d.removed ?? []).some((id) => ids.has(id));
}

/**
 * Screen-sized rings around systems (selection, hover, move ghosts, the system planets were cut
 * from), the port ring and the snap target's ring around a star or a zone's ring, plus the
 * previews of an interaction in progress: the ghosts' lanes, the rubber lines of a pending lane or
 * link, the lanes a mesh action would add, the marquee, and the hovered edge (a lane or a zone's
 * link) with its "×" and the selected lane, the brush circle with what a held stroke would add,
 * remove or cut, and the Shape tool's pending shape, and a multi-selection's pivot and rotate
 * handle while the Select tool is out. It also marks the galaxy origin and, where the galaxy sets
 * one, the core radius stars are meant to stay outside of.
 */
export class HighlightsLayer implements MapLayer {
  readonly id = "highlights" as const;
  readonly container = new Container();
  private readonly hover = ring(HOVER);
  private readonly cutRing = dashedRing(CUT_SOURCE, CUT_SOURCE_DASHES);
  private readonly selectionRings = new RingBatch(SELECTION, "selectionRings", null);
  private readonly ghostRings: RingBatch;
  private readonly systemRings = new Container({ label: "systemRings" });
  /** The rings of the matched, searched, prepared, joining and leaving systems. */
  private readonly rings: SystemRings;
  private readonly previewLines = new Graphics({ label: "previewLines" });
  private readonly edges: EdgeOverlay;
  private readonly marqueeBox = new Graphics();
  private readonly nebulaGhost = new NebulaGhost();
  private readonly origin = originCross();
  private readonly coreRing = new Graphics();
  private readonly addSystem = new AddSystemMark();
  private readonly rotate: RotateHandle;
  /** The plus on every system added this session. */
  private readonly added: RingBatch;
  /** The brush circle and what a held stroke would do. */
  readonly brush = new BrushOverlay();
  /** The Shape tool's pending shape, its handles and what placing it would add. */
  readonly shape = new ShapeOverlay();
  readonly laneDrag: LaneDragOverlay;
  /** The axis or spokes of the symmetry edits repeat under. */
  readonly guide = new SymmetryGuide(mapReach(EMPTY_CONTEXT.kind, EMPTY_CONTEXT.radius));
  private readonly feZoneDrag = new FeZoneDragOverlay();
  private coreRadius = EMPTY_CONTEXT.coreRadius;
  private galaxy = EMPTY_CONTEXT.galaxy;
  private systems: Systems = EMPTY_CONTEXT.systems;
  private selection: ReadonlySet<number> = new Set();
  private hoverId: number | null = null;
  private cutSource: number | null = null;
  private lanePreview: Array<[number, number]> | null = null;
  private marquee: WorldRect | null = null;
  private nebula: NebulaPreview | null = null;
  private camScale = 1;
  private markerK = 1;
  private portCapable = false;
  private readonly scale = { x: 1, y: 1 };
  private readonly pixelScale = { x: 1, y: 1 };

  constructor(private readonly drawn: DrawnPositions) {
    this.laneDrag = new LaneDragOverlay(drawn.at);
    this.edges = new EdgeOverlay(drawn);
    this.rotate = new RotateHandle(drawn);
    this.ghostRings = new RingBatch(GHOST, "ghostRings", drawn);
    this.added = new RingBatch(addedPlus(), "addedMarks", drawn);
    this.rings = new SystemRings(this.systemRings, "", drawn);
    // Each kind draws over the ones named before it.
    for (const [kind, spec] of Object.entries(SYSTEM_RINGS)) {
      this.rings.set(kind, { spec, systems: [] });
    }
    this.container.addChild(
      this.coreRing,
      this.guide.graphics,
      this.origin,
      this.edges.lines,
      this.previewLines,
      this.laneDrag.lines,
      this.addSystem.container,
      this.marqueeBox,
      this.feZoneDrag.container,
      this.nebulaGhost.graphics,
      this.laneDrag.port,
      this.hover,
      this.cutRing,
      this.laneDrag.target,
      this.brush.container,
      this.shape.container,
    );
    this.container.addChild(
      this.selectionRings.container,
      this.ghostRings.container,
      this.systemRings,
      this.added.container,
      this.edges.midpoint,
      this.rotate.container,
    );
  }

  rebuild(ctx: RenderContext): void {
    const loaded = ctx.galaxy !== this.galaxy;
    this.galaxy = ctx.galaxy;
    this.systems = ctx.systems;
    this.laneDrag.setSystems(ctx.systems);
    this.rings.rebuild(ctx);
    if (ctx.coreRadius !== this.coreRadius) {
      this.coreRadius = ctx.coreRadius;
      this.drawCoreRing();
    }
    this.guide.setReach(mapReach(ctx.kind, ctx.radius));
    this.shape.setExtent(mapExtent(ctx.kind, ctx.radius));
    this.shape.setStarClasses(ctx.starClasses);
    if (!loaded) return;
    this.placeAdded();
    this.placeSelection();
    this.placeMarks();
  }

  applyDelta(d: GalaxyDelta): void {
    if (touches(d, this.selection)) this.placeSelection();
    this.rings.applyDelta(d);
    this.placeAdded();
    this.placeMarks();
  }

  onViewport(cam: Camera): void {
    this.markerK = markerScale(cam.scale);
    cam.childScale(this.markerK, this.scale);
    this.hover.scale.set(this.scale.x, this.scale.y);
    this.cutRing.scale.set(this.scale.x, this.scale.y);
    this.selectionRings.setScale(this.scale);
    this.ghostRings.setScale(this.scale);
    this.rings.onViewport(cam);
    this.added.setScale(this.scale);
    cam.childScale(1, this.pixelScale);
    this.edges.midpoint.scale.set(this.pixelScale.x, this.pixelScale.y);
    this.addSystem.setPixelScale(this.pixelScale);
    this.origin.scale.set(this.pixelScale.x, this.pixelScale.y);
    this.shape.onViewport(cam);
    this.rotate.onViewport(cam, this.systems);
    const portCapable = portsAt(cam.scale);
    if (cam.scale !== this.camScale || portCapable !== this.portCapable) {
      this.camScale = cam.scale;
      this.portCapable = portCapable;
      this.laneDrag.onScale(cam.scale, this.markerK, portCapable);
      this.edges.onScale(cam.scale, this.systems);
      this.feZoneDrag.onScale(cam.scale);
      this.brush.onScale(cam.scale);
    }
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.rings.destroy();
    for (const rings of [this.selectionRings, this.ghostRings, this.added]) rings.destroy();
    this.container.destroy({ children: true });
  }

  /** Re-places only the rings and lines of the systems drawn somewhere else now. */
  onDrawn(change: DrawnChange): void {
    const { moved, drag } = change;
    if (moved.size === 0) return;
    if (drag) this.laneDrag.setMoving(this.drawn.drag !== null);
    // The selection's own rings and the rotate handle stay where the systems rest.
    if ((!drag || drag.regrabbed) && movedAny(moved, this.selection)) this.placeSelection();
    else if (drag) this.rotate.place(this.systems);
    this.rings.onDrawn(change);
    for (const id of moved) {
      const s = this.systems.get(id);
      if (s?.added) this.added.move(id, this.drawn.at(s));
    }
    this.placeMarks();
    this.laneDrag.redraw();
  }

  setSelection(ids: readonly number[]): void {
    this.selection = new Set(ids);
    this.rotate.setSelection(ids);
    this.placeSelection();
    this.placeHover();
  }

  setHover(id: number | null): void {
    if (id === this.hoverId) return;
    this.hoverId = id;
    this.laneDrag.setHover(id);
    this.placeHover();
  }

  /** Rings the system planets were cut from, or none. */
  setCutSource(id: number | null): void {
    if (id === this.cutSource) return;
    this.cutSource = id;
    this.place(this.cutRing, id);
  }

  /** The point the selection turns about, as the store holds it; null for its centroid. */
  setRotatePivot(pivot: Pt | null): void {
    this.rotate.setPivot(pivot, this.systems);
  }

  /** Whether the pivot and rotate handle are offered: only while the Select tool is out. */
  setRotateShown(shown: boolean): void {
    this.rotate.setOffered(shown, this.systems);
  }

  setLanePreview(pairs: Array<[number, number]> | null): void {
    this.lanePreview = pairs;
    this.drawPreviews();
  }

  setAddSystemPreview(preview: AddSystemPreview | null): void {
    this.addSystem.set(preview);
  }

  setMatched(ids: ReadonlySet<number>): void {
    this.ringSystems("matchedRings", { systems: ids });
  }

  setSearched(ids: ReadonlySet<number>): void {
    this.ringSystems("searchedRings", { systems: ids });
  }

  /**
   * Rings the systems of the Prepare row the pointer is on, or none; with `onZones`, a system
   * anchoring a fallen empire zone is ringed round its zone.
   */
  setPrepared(ids: ReadonlySet<number>, onZones = false): void {
    this.ringSystems("preparedRings", { systems: ids, onZones });
  }

  /** The ghost ring a nebula drag is proposing, with the systems it would gain and lose. */
  setNebulaPreview(preview: NebulaPreview | null): void {
    this.nebula = preview;
    this.ringSystems("joiningRings", { systems: preview?.joining ?? [] });
    this.placeLeaving();
    this.nebulaGhost.set(preview);
  }

  /** The ring a zone drag is proposing, with the system it would cover ringed as leaving. */
  setFeZonePreview(preview: FeZonePreview | null): void {
    this.feZoneDrag.set(preview);
    this.placeLeaving();
  }

  setMarquee(rect: WorldRect | null): void {
    this.marquee = rect;
    this.drawMarquee();
  }

  setHoverEdge(edge: MapEdge | null): void {
    this.edges.setHovered(edge, this.systems);
  }

  setSelectedLane(lane: LaneRef | null): void {
    this.edges.setSelected(lane, this.systems);
  }

  private ringSystems(kind: keyof typeof SYSTEM_RINGS, round: Omit<RingsRound, "spec">): void {
    this.rings.set(kind, { spec: SYSTEM_RINGS[kind], ...round });
  }

  /** The systems a nebula drag would let go, or the one a zone drag would cover. */
  private placeLeaving(): void {
    const covered = this.feZoneDrag.preview?.blocked;
    const systems = [...(this.nebula?.leaving ?? []), ...(covered ? [covered.id] : [])];
    this.ringSystems("leavingRings", { systems });
  }

  private placeAdded(): void {
    const added: RingAt[] = [];
    for (const s of this.systems.values()) {
      if (!s.added) continue;
      const { x, y } = this.drawn.at(s);
      added.push({ id: s.id, x, y });
    }
    this.added.place(added);
  }

  /** The selection's rings, the dragged ones dimmed; redrawn only when it, a drag or the zoom changes. */
  private placeSelection(): void {
    const bright: RingAt[] = [];
    const dimmed: RingAt[] = [];
    for (const id of this.selection) {
      const s = this.systems.get(id);
      if (!s) continue;
      const { x, y } = this.drawn.restAt(s);
      (this.drawn.isDragged(id) ? dimmed : bright).push({ id, x, y });
    }
    this.selectionRings.place(bright, dimmed);
    this.rotate.place(this.systems);
  }

  /** The hover ring, unless the selection already rings that system, and the port ring. */
  private placeHover(): void {
    const hoverId = this.hoverId !== null && this.selection.has(this.hoverId) ? null : this.hoverId;
    this.place(this.hover, hoverId);
  }

  /** What a handful of systems have at most: the hover, the cut, a drag's ghosts and the edges. */
  private placeMarks(): void {
    this.placeHover();
    this.place(this.cutRing, this.cutSource);
    this.ghostRings.place(this.drawn.drag?.ghosts ?? []);
    this.drawPreviews();
    this.edges.draw(this.systems);
  }

  private place(g: Graphics, id: number | null): void {
    const s = id === null ? undefined : this.systems.get(id);
    placeAt(g, s && this.drawn.at(s));
    if (s) this.drawn.raise(g, s.id);
  }

  private drawPreviews(): void {
    const g = this.previewLines;
    g.clear();
    const segments = ghostLaneSegments(this.systems, this.drawn.drag?.ghosts ?? [], this.drawn.at);
    for (const [a, b] of this.lanePreview ?? []) {
      const from = this.systems.get(a);
      const to = this.systems.get(b);
      if (from && to) segments.push([this.drawn.at(from), this.drawn.at(to)]);
    }
    for (const [a, b] of segments) g.moveTo(a.x, a.y).lineTo(b.x, b.y);
    if (segments.length > 0) g.stroke({ ...GHOST_LANE, pixelLine: true });
  }

  /** A world-space circle of the core radius, stroked one screen pixel wide at any zoom. */
  private drawCoreRing(): void {
    const g = this.coreRing;
    g.clear();
    if (this.coreRadius <= 0) return;
    g.circle(0, 0, this.coreRadius).stroke({ ...CORE_RING, pixelLine: true });
  }

  private drawMarquee(): void {
    const g = this.marqueeBox;
    g.clear();
    const r = this.marquee;
    if (!r) return;
    g.rect(r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0)
      .fill({ color: MARQUEE.color, alpha: MARQUEE.fillAlpha })
      .stroke({ color: MARQUEE.color, alpha: MARQUEE.strokeAlpha, pixelLine: true });
  }
}
