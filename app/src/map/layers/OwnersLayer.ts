import { Container, Graphics, Ticker } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SpecialKind } from "../../generated/SpecialKind";
import type { SystemNode } from "../../generated/SystemNode";
import type { Region } from "../../lib/geometry/polygon";
import { territoryParams, type TerritorySystem } from "../../lib/geometry/territory";
import type { Banding, BandWidths, Reply, Shape } from "../../lib/geometry/territories";
import { InlineTerritoryClient, type TerritoryClient } from "../../lib/geometry/territoryClient";
import { ownerTerritoryKind } from "../../lib/empires/ownership";
import type { Camera } from "../Camera";
import type { OwnerColors } from "../../lib/visual/ownerColors";
import { regionsShown } from "../../lib/empires/precursors";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import { mixColor } from "../../lib/visual/color";
import { EMPHASIS_COLOR } from "../../lib/visual/specialStyle";
import { EmpireLabels } from "./EmpireLabels";
import { sameKeys, type MapLayer } from "./MapLayer";
import {
  boundsOf,
  fillBand,
  fillRegion,
  inGameColor,
  onScreen,
  pointsOf,
  restrokeStale,
  seenThrough,
  strokeInside,
  strokeUnit,
  type Stroked,
} from "./regionPainter";

/**
 * The game's camera distance per unit of map scale: its 35° field of view over a 1440 px tall
 * screen. The border shader blends by this distance over 1600, saturating when zoomed out.
 */
const CAMERA_DISTANCE_PER_SCALE = 720 / Math.tan((17.5 * Math.PI) / 180);
const CAMERA_DISTANCE_FULL = 1600;
/**
 * The game's fill deepens as the camera pulls back, from 0.15 opaque in light close up to solid
 * at 0.57 of the shader's distance.
 */
const FILL_OPACITY_NEAR = 0.15;
const FILL_SOLID_AT = 0.57;
/** The alpha of a solid fill, which leaves the nebulae and zones beneath it visible. */
const FILL_ALPHA = 0.78;
/** The map's background, which the fill's colour allows for. */
const SPACE = 0x05070d;
/** The dust's white haze over a territory is thickest at 0.61 of the shader's distance. */
const HAZE = 0.03;
const HAZE_AT = 0.61;
const HAZE_SPREAD = 0.2;
/**
 * The border band lies inside its own territory, so neighbours' bands sit side by side. The
 * game's widens in world units as the camera pulls back, from about 2.3 close up to 5.4 zoomed out.
 * These are its widths where the field falls as steeply as round a lone system.
 */
const BAND_NEAR_WORLD = 1.6;
const BAND_FAR_WORLD = 5.9;
/** A faint hairline of the fill colour just inside the band, 1 px at every zoom. */
const RIM_PX = 1;
const RIM_ALPHA = 0.5;
/** The outer quarter of the band is darkened, the seam between two neighbours: a band of its own. */
const SEAM_SHARE = 0.25;
const SEAM_DARKEN = 0.14;
/**
 * How far a darker rim of the border colour reaches past the outline, in world units. It shows
 * where three rounded corners meet, which the game leaves a soft dark spot rather than empty.
 */
const GAP_WORLD = 1.4;
const GAP_DARKEN = 0.4;
const EMPHASIS_PX = 3;
const EMPHASIS_GLOW_PX = 18;
const EMPHASIS_GLOW_ALPHA = 0.3;
/**
 * Under the precursor regions a territory is faint and grey, because its coloured band and fill
 * read as one more region.
 */
const UNDER_PRECURSORS_ALPHA = 0.2;
const UNDER_PRECURSORS_GREY = 0x6b7079;
interface CountryShape extends Stroked {
  /** The drawn outline: the country's region with its corners rounded off. */
  outline: Region;
  /** The band, its seam, and the part of the territory inside the band, from the client. */
  band: Region;
  seam: Region;
  inner: Region;
  colors: OwnerColors;
  gap: Graphics;
  fill: Graphics;
  edge: Graphics;
  emphasis: Graphics;
}

/** The border shader's camera-distance factor at `unitsPerPixel`: 0 close up, 1 zoomed out. */
function cameraFar(unitsPerPixel: number): number {
  return Math.min(1, (CAMERA_DISTANCE_PER_SCALE * unitsPerPixel) / CAMERA_DISTANCE_FULL);
}

/** How opaque the game's fill is at camera factor `far`, in the light the game blends in. */
function fillOpacity(far: number): number {
  const t = Math.min(1, far / FILL_SOLID_AT);
  return FILL_OPACITY_NEAR + (1 - FILL_OPACITY_NEAR) * t * t * (3 - 2 * t);
}

function haze(far: number): number {
  return HAZE * Math.exp(-(((far - HAZE_AT) / HAZE_SPREAD) ** 2));
}

/** Every point of the shape's outline and band: what drawing its edge costs. */
function pointCount({ outline, band, seam, inner }: CountryShape): number {
  return pointsOf(outline, band, seam, inner);
}

/**
 * The game's territories: each owner's region from the composed ownership, its corners rounded,
 * filled with its second flag colour and outlined with its first, both as they look on the
 * game's map at the camera's distance. Each separate piece of a region shows the empire's flag
 * symbol over its name, in world units, in the widest room the piece has; they fade out a moment
 * after system names appear. A marauder clan's badge shows a skull in place of a flag. The regions
 * come from the client, a beat later when it is a worker; a delta recomputes only the owners it
 * can have changed.
 */
export class OwnersLayer implements MapLayer {
  readonly id = "owners" as const;
  readonly container = new Container();
  /** The painted regions, hidden with the layer; the emphasis between them and the badges stays. */
  private readonly territories = new Container({ label: "territories" });
  private readonly gaps = new Container({ label: "gaps" });
  private readonly fills = new Container({ label: "fills" });
  private readonly edges = new Container({ label: "edges" });
  private readonly emphases = new Container({ label: "emphases" });
  private readonly labels: EmpireLabels;
  /** The empire names and emblems, above the lanes and stars as in the game. */
  readonly overlay: Container;
  private emphasised = new Set<number>();
  private shownKinds: ReadonlySet<SpecialKind> = new Set();
  private ctx: RenderContext = EMPTY_CONTEXT;
  private underPrecursors = false;
  /** The owner of every system as last sent to the client, hidden ones taken off. */
  private owners: ReadonlyMap<number, number> = EMPTY_CONTEXT.owners;
  private readonly shapes = new Map<number, CountryShape>();
  private unit = 1;
  /** The band widths last asked of the client. */
  private widths: BandWidths = { band: 0, seam: 0 };
  private view: number[] = [-Infinity, -Infinity, Infinity, Infinity];
  private restroking = false;
  private shown = true;
  private clansShown = true;
  /** Bumped with every reset so a reply to an earlier galaxy is told apart and dropped. */
  private epoch = 0;
  private destroyed = false;

  constructor(private readonly client: TerritoryClient = new InlineTerritoryClient()) {
    this.fills.alpha = this.fillAlpha();
    this.labels = new EmpireLabels();
    this.overlay = this.labels.container;
    this.territories.addChild(this.gaps, this.fills, this.edges);
    this.container.addChild(this.territories, this.emphases);
    client.onReply((reply) => this.onReply(reply));
  }

  rebuild(ctx: RenderContext): void {
    const prev = this.ctx;
    this.ctx = ctx;
    this.labels.setContext(ctx);
    const under = regionsShown(ctx.precursors);
    this.territories.alpha = under ? UNDER_PRECURSORS_ALPHA : 1;
    this.labels.setDim(under ? UNDER_PRECURSORS_ALPHA : 1);
    if (under !== this.underPrecursors) {
      this.underPrecursors = under;
      this.gaps.visible = !under;
      for (const [id, shape] of this.shapes) this.paint(id, shape);
    }
    if (
      ctx.galaxy !== prev.galaxy ||
      ctx.kind !== prev.kind ||
      ctx.hiddenOwners !== prev.hiddenOwners ||
      ctx.border !== prev.border ||
      (ctx.table !== prev.table && !sameKeys(ctx.table, prev.table))
    ) {
      this.recompute();
      this.refreshEmphasis();
      return;
    }
    if (ctx.table !== prev.table) {
      for (const [id, shape] of this.shapes) this.paint(id, shape);
      this.labels.retextAll();
      this.refreshEmphasis();
    }
    if (ctx.table !== prev.table || ctx.special !== prev.special) {
      this.labels.placeAll();
      this.labels.layout();
    }
    if (ctx.table === prev.table && ctx.countryTypes !== prev.countryTypes) this.refreshEmphasis();
    if (ctx.hiddenCountries !== prev.hiddenCountries) {
      this.refreshHidden();
      this.labels.layout();
    }
  }

  /** The delta's systems, and any whose composed owner it changed without touching them. */
  applyDelta(d: GalaxyDelta): void {
    const ids = new Set(d.systems.map((s) => s.id));
    const owners = this.hiddenTakenOff(this.ctx.owners);
    if (owners !== this.owners) {
      for (const [id, owner] of owners) if (this.owners.get(id) !== owner) ids.add(id);
      for (const id of this.owners.keys()) if (!owners.has(id)) ids.add(id);
    }
    this.owners = owners;
    const changed: TerritorySystem[] = [];
    for (const id of ids) {
      const s = this.ctx.systems.get(id);
      if (s) changed.push(this.territorySystem(s));
    }
    this.client.apply(changed, d.removed ?? [], this.epoch);
  }

  onViewport(cam: Camera): void {
    this.view = cam.worldBounds();
    const unit = strokeUnit(cam.scale);
    if (unit !== this.unit) {
      this.unit = unit;
      this.fills.alpha = this.fillAlpha();
      for (const shape of this.shapes.values()) this.tint(shape);
      const widths = this.bandWidths();
      if (widths.band !== this.widths.band || widths.seam !== this.widths.seam) {
        this.widths = widths;
        this.client.band(widths, this.epoch);
      }
      if (!this.restroking && this.shapes.size > 0) {
        this.restroking = true;
        Ticker.shared.add(this.restrokeTick, this);
      }
    }
    this.labels.onViewport(cam.scale);
  }

  /** The countries' territories go with the layer; the emphasis of the kinds shown as points of interest stays. */
  setVisible(v: boolean): void {
    this.shown = v;
    this.applyVisibility();
  }

  /** The clans' territories go with the marauder clans layer, whatever this one is set to. */
  setClansShown(v: boolean): void {
    this.clansShown = v;
    this.applyVisibility();
  }

  setShownKinds(kinds: ReadonlySet<SpecialKind>): void {
    this.shownKinds = kinds;
    this.refreshEmphasis();
  }

  destroy(): void {
    this.destroyed = true;
    this.client.destroy();
    Ticker.shared.remove(this.restrokeTick, this);
    this.container.destroy({ children: true });
    this.labels.destroy();
  }

  private applyVisibility(): void {
    this.territories.visible = this.shown || this.clansShown;
    this.labels.setShown(this.shown);
    this.container.visible = this.shown || this.clansShown || this.emphasised.size > 0;
    this.refreshHidden();
  }

  /** The composed owners with every system the map is hiding the owner of taken off. */
  private hiddenTakenOff(owners: ReadonlyMap<number, number>): ReadonlyMap<number, number> {
    const hidden = this.ctx.hiddenOwners;
    if (hidden.size === 0) return owners;
    const out = new Map(owners);
    for (const id of hidden) out.delete(id);
    return out;
  }

  private territorySystem(s: SystemNode): TerritorySystem {
    return {
      id: s.id,
      x: s.x,
      y: s.y,
      owner: this.owners.get(s.id) ?? null,
      lanes: s.lanes,
    };
  }

  /** Every owner in the table gets a territory; the other owners' systems only clip. */
  private recompute(): void {
    this.epoch++;
    this.owners = this.hiddenTakenOff(this.ctx.owners);
    const systems = [...this.ctx.systems.values()].map((s) => this.territorySystem(s));
    this.widths = this.bandWidths();
    const params = territoryParams(this.ctx.border);
    this.client.reset(systems, params, this.ctx.table.keys(), this.widths, this.epoch);
  }

  /**
   * A reset answers for the whole galaxy, an apply for the countries it touched, and a band
   * request for the countries whose band it changed.
   */
  private onReply(reply: Reply): void {
    if (this.destroyed || reply.epoch < this.epoch || reply.kind === "regions") return;
    if (reply.kind === "band") {
      for (const [id, banding] of reply.bands) this.reband(id, banding);
      return;
    }
    if (reply.kind === "reset") {
      const kept = new Set(reply.shapes.map(([id]) => id));
      for (const id of [...this.shapes.keys()]) if (!kept.has(id)) this.remove(id);
    } else {
      for (const id of reply.removed) this.remove(id);
    }
    for (const [id, shape] of reply.shapes) this.show(id, shape);
    this.labels.layout();
  }

  private reband(id: number, banding: Banding): void {
    const shape = this.shapes.get(id);
    if (!shape) return;
    Object.assign(shape, banding);
    shape.points = pointCount(shape);
    this.drawEdge(shape);
  }

  private show(id: number, { outline, scans, band, seam, inner }: Shape): void {
    let shape = this.shapes.get(id);
    if (!shape) {
      shape = {
        outline: [],
        band: [],
        seam: [],
        inner: [],
        colors: { outline: 0, fill: 0 },
        gap: new Graphics(),
        fill: new Graphics(),
        edge: new Graphics(),
        emphasis: new Graphics(),
        unit: 0,
        bounds: [0, 0, 0, 0],
        points: 0,
      };
      this.gaps.addChild(shape.gap);
      this.fills.addChild(shape.fill);
      this.edges.addChild(shape.edge);
      this.emphases.addChild(shape.emphasis);
      this.shapes.set(id, shape);
    }
    shape.outline = outline;
    shape.band = band;
    shape.seam = seam;
    shape.inner = inner;
    shape.bounds = boundsOf(outline);
    shape.points = pointCount(shape);
    this.labels.set(id, scans);
    this.paint(id, shape);
    this.drawEmphasis(id, shape);
    this.applyHidden(id, shape);
  }

  /** The eye in the Empires list: a hidden country keeps its shape but paints nothing. */
  private refreshHidden(): void {
    for (const [id, shape] of this.shapes) this.applyHidden(id, shape);
    this.labels.refreshVisibility();
  }

  private applyHidden(id: number, shape: CountryShape): void {
    const listed = !this.ctx.hiddenCountries.has(id);
    const painted = listed && (this.isClan(id) ? this.clansShown : this.shown);
    shape.gap.visible = painted;
    shape.fill.visible = painted;
    shape.edge.visible = painted;
    shape.emphasis.visible = listed;
  }

  private isClan(id: number): boolean {
    return this.ctx.table.get(id)?.kind === "marauder_clan";
  }

  private remove(id: number): void {
    const shape = this.shapes.get(id);
    if (!shape) return;
    shape.gap.destroy();
    shape.fill.destroy();
    shape.edge.destroy();
    shape.emphasis.destroy();
    this.shapes.delete(id);
    this.labels.remove(id);
  }

  private paint(id: number, shape: CountryShape): void {
    const colors = this.ctx.table.get(id)?.colors;
    if (!colors) return;
    shape.colors = colors;
    this.drawFill(shape);
    this.drawEdge(shape);
  }

  private drawFill(shape: CountryShape): void {
    const { gap, fill, outline } = shape;
    gap.clear();
    for (const ring of outline.flat()) gap.poly(ring, true);
    gap.stroke({ color: 0xffffff, width: 2 * GAP_WORLD, join: "round" });
    fill.clear();
    fillRegion(fill, outline, { color: 0xffffff });
    this.tint(shape);
  }

  /** Recolours the white rim and fill for the camera's distance without tessellating them again. */
  private tint({ gap, fill, colors }: CountryShape): void {
    gap.tint = mixColor(this.shownColor(colors.outline), 0x000000, GAP_DARKEN);
    const target = this.shownColor(colors.fill, fillOpacity(cameraFar(this.unit)));
    fill.tint = this.underPrecursors ? target : seenThrough(target, this.fillAlpha(), SPACE);
  }

  private fillAlpha(): number {
    return FILL_ALPHA * onScreen(fillOpacity(cameraFar(this.unit)));
  }

  /** `color` as in the game, or one grey for every empire while the precursor regions show. */
  private shownColor(color: number, opacity = 1): number {
    if (this.underPrecursors) return UNDER_PRECURSORS_GREY;
    return inGameColor(color, opacity, haze(cameraFar(this.unit)));
  }

  private bandWidths(): BandWidths {
    const band = BAND_NEAR_WORLD + (BAND_FAR_WORLD - BAND_NEAR_WORLD) * cameraFar(this.unit);
    return { band, seam: band * SEAM_SHARE };
  }

  /**
   * The band and its darker seam, both regions inside the territory, and the fill colour's
   * hairline just inside the band.
   */
  private drawEdge(shape: CountryShape): void {
    const { edge, colors } = shape;
    edge.clear();
    shape.unit = this.unit;
    const color = this.shownColor(colors.outline);
    fillBand(edge, shape, { color, alpha: 1, seamDarken: SEAM_DARKEN });
    if (shape.inner.length === 0) return;
    strokeInside(edge, shape.inner, {
      color: this.shownColor(colors.fill),
      width: RIM_PX * this.unit,
      alpha: RIM_ALPHA,
    });
  }

  /**
   * Restrokes the territories drawn at another unit than the camera's, those in view first,
   * until the frame's budget is spent; the rest wait for the next frame. The cost is counted
   * in outline points, because the strokes are tessellated when the frame renders.
   */
  private restrokeTick(): void {
    const done = restrokeStale(this.shapes, this.unit, this.view, (id, shape) => {
      this.drawEdge(shape);
      this.drawEmphasis(id, shape);
    });
    if (!done) return;
    this.restroking = false;
    Ticker.shared.remove(this.restrokeTick, this);
  }

  /** Clans and fallen empires are marked by their borders while the special layer shows their kind. */
  private refreshEmphasis(): void {
    const emphasised = new Set<number>();
    for (const entry of this.ctx.table.values()) {
      const kind = ownerTerritoryKind(entry, this.ctx.countryTypes);
      if (kind !== null && this.shownKinds.has(kind)) emphasised.add(entry.id);
    }
    this.emphasised = emphasised;
    for (const [id, shape] of this.shapes) this.drawEmphasis(id, shape);
    this.applyVisibility();
  }

  private drawEmphasis(id: number, { emphasis, outline }: CountryShape): void {
    emphasis.clear();
    if (!this.emphasised.has(id)) return;
    for (const ring of outline.flat()) emphasis.poly(ring, true);
    emphasis.stroke({
      color: EMPHASIS_COLOR,
      width: EMPHASIS_GLOW_PX * this.unit,
      alpha: EMPHASIS_GLOW_ALPHA,
      join: "round",
    });
    for (const ring of outline.flat()) emphasis.poly(ring, true);
    emphasis.stroke({
      color: EMPHASIS_COLOR,
      width: EMPHASIS_PX * this.unit,
      join: "round",
    });
  }
}
