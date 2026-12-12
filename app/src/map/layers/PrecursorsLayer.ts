import { Container, Graphics, Ticker } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SystemNode } from "../../generated/SystemNode";
import type { PieceScan } from "../../lib/geometry/labelFit";
import type { Region } from "../../lib/geometry/polygon";
import type { Pt } from "../../lib/geometry/pt";
import type { Reply } from "../../lib/geometry/territories";
import { territoryParams, type TerritorySystem } from "../../lib/geometry/territory";
import { InlineTerritoryClient, type TerritoryClient } from "../../lib/geometry/territoryClient";
import type { BorderDefines } from "../../generated/BorderDefines";
import {
  precursorGroups,
  samePrecursorSystems,
  type PrecursorRegion,
  type PrecursorRegions,
} from "../../lib/precursors";
import { precursorColor } from "../../lib/visual/precursorColors";
import type { Camera } from "../Camera";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import { DrawnPositions } from "../drawnPositions";
import { OwnedTooltip } from "../ownedTooltip";
import { regionsAt } from "../picking/regions";
import type { MapLayer } from "./MapLayer";
import { LabelBoard, PieceLabels } from "./PieceLabels";
import {
  boundsOf,
  desaturate,
  fillRegion,
  pointsOf,
  restrokeStale,
  strokeInside,
  strokeUnit,
  type Stroked,
} from "./regionPainter";

/**
 * A region's band and the line along its edge, in screen pixels. They are narrower than an
 * empire's band, so the two stay apart where both layers are on.
 */
const BAND_PX = 6;
const BAND_ALPHA = 0.3;
const LINE_PX = 1.5;
const LINE_ALPHA = 0.9;
/**
 * Every region's fill, light enough that two or three overlapping regions blend into a tint of
 * their own and the systems under them stay readable.
 */
const FILL_ALPHA = 0.1;
/** The soloed region's fill, light enough to leave the empires under it readable. */
const SOLO_FILL_ALPHA = 0.13;
/** The regions under the pointer, filled strongly, and the others faded while they are. */
const HOVER_FILL_ALPHA = 0.25;
const FADED_FILL_ALPHA = 0.04;
const FADED_EDGE_ALPHA = 0.25;
/** The other regions while one is soloed: a faded hairline. */
const HAIRLINE_PX = 1;
const HAIRLINE_ALPHA = 0.4;
const HAIRLINE_SATURATION = 0.6;
/**
 * Where precursor names place among a board's labellers. The map gives them a board of their own,
 * so they take the best room in each region even over an empire's name, which is dimmed under them.
 */
const PRECURSOR_LABEL_RANK = 1;
/** `drawEdge` strokes the outline twice, the band and then the line. */
const STROKES_PER_EDGE = 2;

const TOOLTIP_LABEL = "Precursors";
const NO_PRECURSOR_LINE = "No precursor";
/** Between the names of the regions under the pointer, in its tooltip. */
const REGION_SEPARATOR = " · ";

/** Whether a system stands where it stood, on the same lanes. */
function sameGround(a: TerritorySystem, b: SystemNode): boolean {
  if (a.x !== b.x || a.y !== b.y || a.lanes.length !== b.lanes.length) return false;
  return a.lanes.every((lane, i) => lane.to === b.lanes[i].to);
}

interface RegionShape extends Stroked {
  region: PrecursorRegion;
  outline: Region;
  fill: Graphics;
  edge: Graphics;
}

/**
 * Each precursor's region as a band in its colour over a light fill, traced as if its systems
 * were one empire's and every other system unowned, so overlapping regions cross and their fills
 * blend. Every region is named in each of its pieces. Soloed from the Layers legend, a region is
 * the only one filled and named, and the others thin to a hairline. The regions under the pointer
 * come to the front and are named in a tooltip, and hovering a system lists its precursors.
 * `PrecursorRingsLayer` rings the member systems close up.
 *
 * The regions are traced on the plane, as the empires' are, and again only when a system's
 * precursors, where the systems stand and connect, or the border defines change. Hiding a
 * precursor keeps its region, and a new name only retexts it.
 */
export class PrecursorsLayer implements MapLayer {
  readonly id = "precursors" as const;
  /** The regions, drawn above the empires' fills and under the lanes and stars. */
  readonly container = new Container({ label: "regions" });
  private readonly fills = new Container({ label: "fills" });
  private readonly edges = new Container({ label: "edges" });
  private readonly labels: PieceLabels<string>;
  /** The regions' names, above the lanes and stars as the empires' are. */
  readonly overlay: Container;
  private readonly tip = new OwnedTooltip();
  private ctx: RenderContext = EMPTY_CONTEXT;
  private readonly shapes = new Map<string, RegionShape>();
  /** The precursor keys the legend lists and does not hide. */
  private listed: ReadonlySet<string> = new Set();
  private solo: string | null = null;
  private unit = 1;
  private view: number[] = [-Infinity, -Infinity, Infinity, Infinity];
  private restroking = false;
  private cam: Camera | null = null;
  private hovered: number | null = null;
  /** The world point the pointer rests on, and the regions under it in the legend's order. */
  private point: Pt | null = null;
  private fronted: readonly string[] = [];
  private shown = true;
  /** The precursors the regions were last asked for, and the defines and systems as they were. */
  private asked: PrecursorRegions | null = null;
  private askedBorder: BorderDefines | null = null;
  private ground = new Map<number, TerritorySystem>();
  /** Systems moved or reconnected while there were no precursors to ask about. */
  private stale = false;
  /** Bumped with every request so an answer to an earlier one is told apart and dropped. */
  private epoch = 0;
  private destroyed = false;

  constructor(
    private readonly drawn: DrawnPositions,
    private readonly client: TerritoryClient = new InlineTerritoryClient(),
    board: LabelBoard = new LabelBoard(),
  ) {
    this.labels = new PieceLabels<string>(
      {
        text: (key) => this.shapes.get(key)?.region.name ?? "",
        shown: (key) => this.featured(key),
        minWidth: () => this.ctx.border.name_min_width,
        outlined: true,
      },
      board,
      PRECURSOR_LABEL_RANK,
    );
    this.overlay = this.labels.container;
    this.container.addChild(this.fills, this.edges);
    client.onReply((reply) => this.onReply(reply));
  }

  rebuild(ctx: RenderContext): void {
    const prev = this.ctx;
    this.ctx = ctx;
    if (ctx.galaxy !== prev.galaxy) this.forget();
    const { precursors } = ctx;
    const filtered =
      precursors !== prev.precursors || ctx.hiddenPrecursors !== prev.hiddenPrecursors;
    if (filtered) this.listed = listedKeys(precursors, ctx.hiddenPrecursors);
    if (precursors.legend.length > 0) {
      if (
        this.stale ||
        this.asked === null ||
        this.askedBorder !== ctx.border ||
        !samePrecursorSystems(this.asked, precursors)
      ) {
        this.ask();
      } else if (this.asked !== precursors) {
        this.rename(precursors);
      }
    }
    if (!filtered) return;
    this.repaint();
    this.front();
    this.showTip();
  }

  /** A delta that moves, reconnects, adds or removes a system traces the regions again. */
  applyDelta(d: GalaxyDelta): void {
    if (this.asked === null) return;
    const moved =
      (d.removed?.length ?? 0) > 0 ||
      d.systems.some((s) => {
        const was = this.ground.get(s.id);
        return !was || !sameGround(was, s);
      });
    if (!moved) return;
    this.stale = true;
    if (this.ctx.precursors.legend.length > 0) this.ask();
  }

  onViewport(cam: Camera): void {
    this.cam = cam;
    this.view = cam.worldBounds();
    const unit = strokeUnit(cam.scale);
    if (unit !== this.unit) {
      this.unit = unit;
      if (!this.restroking && this.shapes.size > 0) {
        this.restroking = true;
        Ticker.shared.add(this.restrokeTick, this);
      }
    }
    this.labels.onViewport(cam.scale);
  }

  setVisible(v: boolean): void {
    this.shown = v;
    this.container.visible = v;
    this.labels.setShown(v);
    this.front();
    this.showTip();
  }

  setSoloPrecursor(key: string | null): void {
    if (key === this.solo) return;
    this.solo = key;
    this.repaint();
    this.refront();
  }

  setHovered(id: number | null): void {
    this.hovered = id;
    this.showTip();
  }

  /** Off a system the tooltip follows the pointer; a hovered system's own stays where it is. */
  setHoverPoint(at: Pt | null): void {
    this.point = at;
    this.front();
    if (this.hovered === null) this.showTip();
  }

  destroy(): void {
    this.destroyed = true;
    this.client.destroy();
    Ticker.shared.remove(this.restrokeTick, this);
    this.tip.hide();
    this.labels.destroy();
    this.container.destroy({ children: true });
  }

  /** The soloed precursor while the legend lists and shows it, else null. */
  private soloShown(): string | null {
    return this.solo !== null && this.listed.has(this.solo) ? this.solo : null;
  }

  /** Whether region `key` is filled and named: every listed one, or the soloed one alone. */
  private featured(key: string): boolean {
    const solo = this.soloShown();
    return solo === null ? this.listed.has(key) : key === solo;
  }

  /**
   * Brings the featured regions under the pointer to the front and fades the rest, or gives every
   * region its resting look once there are none; whether that changed which regions are in front.
   */
  private front(): boolean {
    const keys = this.regionsUnderPointer();
    if (keys.length === this.fronted.length && keys.every((key, i) => key === this.fronted[i])) {
      return false;
    }
    this.fronted = keys;
    for (const key of keys) {
      const shape = this.shapes.get(key);
      if (!shape) continue;
      this.fills.setChildIndex(shape.fill, this.fills.children.length - 1);
      this.edges.setChildIndex(shape.edge, this.edges.children.length - 1);
    }
    for (const [key, shape] of this.shapes) this.emphasise(key, shape);
    return true;
  }

  /** The regions under the pointer again, once what is drawn changed under it. */
  private refront(): void {
    if (this.front() && this.hovered === null) this.showTip();
  }

  /** The featured regions under the pointer, in the legend's order. */
  private regionsUnderPointer(): string[] {
    const { point } = this;
    if (point === null || !this.shown) return [];
    const featured = this.ctx.precursors.legend.flatMap((region) => {
      const shape = this.shapes.get(region.key);
      return shape && this.featured(region.key) ? [[region.key, shape] as const] : [];
    });
    return regionsAt(point, featured);
  }

  /** Drops every region of the galaxy that was open, and any answer still to come for it. */
  private forget(): void {
    this.epoch++;
    this.asked = null;
    this.askedBorder = null;
    this.ground = new Map();
    this.stale = false;
    for (const key of [...this.shapes.keys()]) this.remove(key);
  }

  private ask(): void {
    this.epoch++;
    this.asked = this.ctx.precursors;
    this.askedBorder = this.ctx.border;
    this.stale = false;
    this.ground = new Map();
    for (const s of this.ctx.systems.values()) {
      this.ground.set(s.id, { id: s.id, x: s.x, y: s.y, owner: null, lanes: s.lanes });
    }
    const params = territoryParams(this.ctx.border);
    const groups = precursorGroups(this.asked);
    this.client.regions(this.ground.values(), params, groups, this.epoch);
  }

  private onReply(reply: Reply): void {
    if (this.destroyed || reply.kind !== "regions" || reply.epoch !== this.epoch) return;
    const byIndex = new Map(this.asked?.legend.map((region) => [region.index, region]));
    const kept = new Set<string>();
    for (const [index, { outline, scans }] of reply.outlines) {
      const region = byIndex.get(index);
      if (!region) continue;
      kept.add(region.key);
      this.show(region, outline, scans);
    }
    for (const key of [...this.shapes.keys()]) if (!kept.has(key)) this.remove(key);
    this.labels.refreshVisibility();
    this.labels.layout();
    this.refront();
  }

  /** Takes the precursors' names from `precursors`, whose systems are those already traced. */
  private rename(precursors: PrecursorRegions): void {
    this.asked = precursors;
    for (const region of precursors.legend) {
      const shape = this.shapes.get(region.key);
      if (shape) shape.region = region;
    }
    this.labels.retextAll();
    this.labels.layout();
  }

  private show(region: PrecursorRegion, outline: Region, scans: PieceScan[]): void {
    let shape = this.shapes.get(region.key);
    if (!shape) {
      shape = {
        region,
        outline,
        fill: new Graphics(),
        edge: new Graphics(),
        unit: 0,
        bounds: [0, 0, 0, 0],
        points: 0,
      };
      this.fills.addChild(shape.fill);
      this.edges.addChild(shape.edge);
      this.shapes.set(region.key, shape);
    }
    shape.region = region;
    shape.outline = outline;
    shape.bounds = boundsOf(outline);
    shape.points = STROKES_PER_EDGE * pointsOf(outline);
    this.labels.set(region.key, scans);
    const color = precursorColor(region.index);
    for (const piece of this.labels.badgesOf(region.key)?.pieces ?? []) piece.label.tint = color;
    this.drawFill(region.key, shape);
    this.drawEdge(region.key, shape);
  }

  private remove(key: string): void {
    const shape = this.shapes.get(key);
    if (!shape) return;
    shape.fill.destroy();
    shape.edge.destroy();
    this.shapes.delete(key);
    this.labels.remove(key);
  }

  /** Every region drawn again for what is hidden and soloed, and the featured ones named. */
  private repaint(): void {
    for (const [key, shape] of this.shapes) {
      this.drawFill(key, shape);
      this.drawEdge(key, shape);
    }
    this.labels.refreshVisibility();
    this.labels.layout();
  }

  /** The fill at full strength, which `emphasise` turns down to what the region shows. */
  private drawFill(key: string, shape: RegionShape): void {
    const { fill, outline, region } = shape;
    fill.clear();
    fill.visible = this.featured(key);
    this.emphasise(key, shape);
    if (!fill.visible) return;
    fillRegion(fill, outline, { color: precursorColor(region.index) });
  }

  /** How strongly region `key` is filled and edged, for whether it is in front, faded or neither. */
  private emphasise(key: string, { fill, edge }: RegionShape): void {
    const front = this.fronted.length === 0 ? null : this.fronted.includes(key);
    const resting = this.soloShown() === null ? FILL_ALPHA : SOLO_FILL_ALPHA;
    fill.alpha = front === null ? resting : front ? HOVER_FILL_ALPHA : FADED_FILL_ALPHA;
    edge.alpha = front === false ? FADED_EDGE_ALPHA : 1;
  }

  /** The band and the line along the edge, or a hairline while another region is soloed. */
  private drawEdge(key: string, shape: RegionShape): void {
    const { edge, outline, region } = shape;
    edge.clear();
    shape.unit = this.unit;
    edge.visible = this.listed.has(key);
    if (!edge.visible) return;
    const color = precursorColor(region.index);
    const solo = this.soloShown();
    if (solo !== null && solo !== key) {
      strokeInside(edge, outline, {
        color: desaturate(color, HAIRLINE_SATURATION),
        width: HAIRLINE_PX * this.unit,
        alpha: HAIRLINE_ALPHA,
      });
      return;
    }
    strokeInside(edge, outline, { color, width: BAND_PX * this.unit, alpha: BAND_ALPHA });
    strokeInside(edge, outline, { color, width: LINE_PX * this.unit, alpha: LINE_ALPHA });
  }

  private restrokeTick(): void {
    const done = restrokeStale(this.shapes, this.unit, this.view, (key, shape) =>
      this.drawEdge(key, shape),
    );
    if (!done) return;
    this.restroking = false;
    Ticker.shared.remove(this.restrokeTick, this);
  }

  /**
   * The hovered system's precursors, or else the names of the regions under the pointer where no
   * other part of the map has a tooltip up, while the layer is on and knows them.
   */
  private showTip(): void {
    const { precursors, systems } = this.ctx;
    const system = this.hovered === null ? undefined : systems.get(this.hovered);
    if (!this.shown || !this.cam || precursors.legend.length === 0) {
      this.tip.hide();
      return;
    }
    const names = new Map(precursors.legend.map((region) => [region.key, region.name]));
    if (!system) {
      this.showRegionsTip(names);
      return;
    }
    const keys = precursors.bySystem.get(system.id) ?? [];
    const value = keys.map((key) => names.get(key) ?? key).join(", ");
    const at = this.drawn.at(system);
    const { x, y } = this.cam.worldToScreen(at.x, at.y);
    this.tip.show({
      x,
      y,
      title: this.ctx.nodeName(system.name),
      lines: [keys.length === 0 ? NO_PRECURSOR_LINE : { label: TOOLTIP_LABEL, value }],
    });
  }

  private showRegionsTip(names: ReadonlyMap<string, string>): void {
    const { point, cam } = this;
    if (point === null || cam === null || this.fronted.length === 0) {
      this.tip.hide();
      return;
    }
    const { x, y } = cam.worldToScreen(point.x, point.y);
    const title = this.fronted.map((key) => names.get(key) ?? key).join(REGION_SEPARATOR);
    if (!this.tip.showUnlessTaken({ x, y, title, lines: [] })) this.tip.hide();
  }
}

/** The precursors `regions` lists less the ones `hidden` names. */
function listedKeys(regions: PrecursorRegions, hidden: ReadonlySet<string>): ReadonlySet<string> {
  return new Set(regions.legend.map((region) => region.key).filter((key) => !hidden.has(key)));
}
