import { type Container, Graphics } from "pixi.js";
import { inRegion, type Region } from "../../lib/geometry/polygon";
import type { Pt } from "../../lib/geometry/pt";
import type { Banding, Shape } from "../../lib/geometry/territories";
import type { OwnerColors } from "../../lib/visual/ownerColors";
import { EMPHASIS_COLOR } from "../../lib/visual/specialStyle";
import {
  boundsOf,
  fillBand,
  fillRegion,
  pointsOf,
  strokeInside,
  type Stroked,
} from "./regionPainter";
import type { TerritoryLook } from "./territoryLook";

/** A faint hairline of the fill colour just inside the band, 1 px at every zoom. */
const RIM_PX = 1;
const RIM_ALPHA = 0.5;
/** How much darker the seam is than the rest of the band. */
const SEAM_DARKEN = 0.14;
/**
 * How far a darker rim of the border colour reaches past the outline, in world units. It shows
 * where three rounded corners meet, which the game leaves a soft dark spot rather than empty.
 */
const GAP_WORLD = 1.4;
const EMPHASIS_PX = 3;
const EMPHASIS_GLOW_PX = 18;
const EMPHASIS_GLOW_ALPHA = 0.3;

/** What the territories are drawn into, from the bottom up. */
export interface TerritoryPlanes {
  readonly gaps: Container;
  readonly fills: Container;
  readonly edges: Container;
  readonly emphases: Container;
}

/** One country's territory: its region as the client traced it, and what paints it. */
export class Territory implements Stroked {
  unit = 0;
  bounds: number[] = [0, 0, 0, 0];
  points = 0;
  /** The drawn outline: the country's region with its corners rounded off. */
  private outline: Region = [];
  /** The band, its seam, and the part of the territory inside the band. */
  private banding: Banding = { band: [], seam: [], inner: [] };
  private colors: OwnerColors = { outline: 0, fill: 0 };
  private readonly gap = new Graphics();
  private readonly fill = new Graphics();
  private readonly edge = new Graphics();
  private readonly emphasis = new Graphics();

  constructor(
    planes: TerritoryPlanes,
    private readonly look: TerritoryLook,
  ) {
    planes.gaps.addChild(this.gap);
    planes.fills.addChild(this.fill);
    planes.edges.addChild(this.edge);
    planes.emphases.addChild(this.emphasis);
  }

  /** Takes a newly traced region, for the paint that follows. */
  reshape({ outline, band, seam, inner }: Shape): void {
    this.outline = outline;
    this.bounds = boundsOf(outline);
    this.setBanding({ band, seam, inner });
  }

  /** Takes and draws the band of new widths. */
  reband({ band, seam, inner }: Banding): void {
    this.setBanding({ band, seam, inner });
    this.drawEdge();
  }

  paint(colors: OwnerColors): void {
    this.colors = colors;
    this.drawFill();
    this.drawEdge();
  }

  /** Recolours the white rim and fill for the camera's distance without tessellating them again. */
  tint(): void {
    this.gap.tint = this.look.gapTint(this.colors.outline);
    this.fill.tint = this.look.fillTint(this.colors.fill);
  }

  /**
   * The band and its darker seam, both regions inside the territory, and the fill colour's
   * hairline just inside the band.
   */
  drawEdge(): void {
    const { edge, colors, banding, look } = this;
    edge.clear();
    this.unit = look.unit;
    const color = look.shown(colors.outline);
    fillBand(edge, banding, { color, alpha: 1, seamDarken: SEAM_DARKEN });
    if (banding.inner.length === 0) return;
    strokeInside(edge, banding.inner, {
      color: look.shown(colors.fill),
      width: RIM_PX * look.unit,
      alpha: RIM_ALPHA,
    });
  }

  /** A glowing line along the outline of a country shown as a point of interest. */
  drawEmphasis(on: boolean): void {
    const { emphasis, outline, look } = this;
    emphasis.clear();
    if (!on) return;
    for (const ring of outline.flat()) emphasis.poly(ring, true);
    emphasis.stroke({
      color: EMPHASIS_COLOR,
      width: EMPHASIS_GLOW_PX * look.unit,
      alpha: EMPHASIS_GLOW_ALPHA,
      join: "round",
    });
    for (const ring of outline.flat()) emphasis.poly(ring, true);
    emphasis.stroke({ color: EMPHASIS_COLOR, width: EMPHASIS_PX * look.unit, join: "round" });
  }

  /** Whether the territory is painted and world point `at` is inside it. */
  paintedAt(at: Pt): boolean {
    return this.fill.visible && inRegion(at, this.outline);
  }

  setShown(painted: boolean, emphasised: boolean): void {
    for (const g of [this.gap, this.fill, this.edge]) g.visible = painted;
    this.emphasis.visible = emphasised;
  }

  destroy(): void {
    for (const g of [this.gap, this.fill, this.edge, this.emphasis]) g.destroy();
  }

  private setBanding(banding: Banding): void {
    this.banding = banding;
    this.points = pointsOf(this.outline, banding.band, banding.seam, banding.inner);
  }

  private drawFill(): void {
    const { gap, fill, outline } = this;
    gap.clear();
    for (const ring of outline.flat()) gap.poly(ring, true);
    gap.stroke({ color: 0xffffff, width: 2 * GAP_WORLD, join: "round" });
    fill.clear();
    fillRegion(fill, outline, { color: 0xffffff });
    this.tint();
  }
}
