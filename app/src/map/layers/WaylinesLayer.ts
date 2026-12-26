import { Container, Graphics } from "pixi.js";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { Wayline } from "../../generated/Wayline";
import type { Waystation } from "../../generated/Waystation";
import { isWaystationLevel, starbaseName } from "../../lib/details/starbaseLabels";
import { labelTier } from "../../lib/visual/labels";
import { badgeGeometry, badgeSide } from "../../lib/visual/specialStyle";
import type { Camera } from "../Camera";
import { EMPTY_CONTEXT, type RenderContext, type Systems } from "../RenderContext";
import { DrawnPositions, movedAny, type DrawnChange } from "../drawnPositions";
import { Badge, BADGE_RING_RADIUS } from "./badge";
import { evenDashedLine } from "./dashes";
import { HoverTips, type Tip } from "./HoverTips";
import { markerScale, type MapLayer } from "./MapLayer";
import { msg, onTextChange, t } from "../../lib/i18n";

/** The band the game lays over the lane: broad, translucent grey, its dashes twice their gaps. */
const BAND = { color: 0xd6dde3, alpha: 0.35, width: 3, dash: 6, gap: 3 };

/** The level a badge wears until the system's details say which one its station has reached. */
const UNREAD_LEVEL = "starbase_level_waystation_1";

const NO_STATIONS: ReadonlyMap<number, Waystation> = new Map();

interface StationBadge {
  station: Waystation;
  badge: Badge;
}

/**
 * A save's wayline network as the game draws it: a dashed grey band along the lane between two
 * waystations, and a badge naming its level on every station's star. Once system names show,
 * the badge is its ring alone.
 */
export class WaylinesLayer implements MapLayer {
  readonly id = "waylines" as const;
  readonly container = new Container();
  private readonly bands = new Graphics({ label: "bands" });
  /** The bands of the systems being dragged, apart so a move draws no others again. */
  private readonly draggedBands = new Graphics({ label: "draggedBands" });
  private readonly badgeLayer = new Container({ label: "badges" });
  private readonly badges: StationBadge[] = [];
  /** Network → how many stations stand in it, for what a badge's tooltip says. */
  private readonly counts = new Map<number, number>();
  private galaxy = EMPTY_CONTEXT.galaxy;
  private systems: Systems = EMPTY_CONTEXT.systems;
  private waylines: readonly Wayline[] = EMPTY_CONTEXT.waylines;
  private stations: ReadonlyMap<number, Waystation> = NO_STATIONS;
  private details: ReadonlyMap<number, SystemDetails> = EMPTY_CONTEXT.details;
  private nodeName = EMPTY_CONTEXT.nodeName;
  private names = EMPTY_CONTEXT.names;
  private levels = EMPTY_CONTEXT.starbaseLevels;
  private readonly badgeScale = { x: 1, y: 1 };
  private ringScale = 1;
  private tier = labelTier(0);
  private readonly hover = new HoverTips();
  private readonly unsubscribeText = onTextChange(() => this.place());

  constructor(private readonly drawn: DrawnPositions) {
    this.container.addChild(this.bands, this.draggedBands, this.badgeLayer);
  }

  rebuild(ctx: RenderContext): void {
    const same =
      ctx.galaxy === this.galaxy &&
      ctx.systems === this.systems &&
      ctx.waylines === this.waylines &&
      ctx.waystations === this.stations &&
      ctx.details === this.details &&
      ctx.names === this.names &&
      ctx.starbaseLevels === this.levels;
    const restation = ctx.galaxy !== this.galaxy || ctx.waystations !== this.stations;
    this.galaxy = ctx.galaxy;
    this.systems = ctx.systems;
    this.waylines = ctx.waylines;
    this.stations = ctx.waystations;
    this.details = ctx.details;
    this.nodeName = ctx.nodeName;
    this.names = ctx.names;
    this.levels = ctx.starbaseLevels;
    if (same) return;
    if (restation) this.build();
    this.place();
    this.draw();
  }

  applyDelta(): void {
    this.place();
    this.draw();
  }

  onViewport(cam: Camera): void {
    cam.childScale(1, this.badgeScale);
    this.ringScale = markerScale(cam.scale);
    for (const { badge } of this.badges) badge.setScale(this.badgeScale, this.ringScale);
    const tier = labelTier(cam.scale);
    if (tier !== this.tier) {
      this.tier = tier;
      this.place();
    }
  }

  onDrawn({ moved, drag }: DrawnChange): void {
    for (const { station, badge } of this.badges) {
      if (moved.has(station.system)) this.stand(badge, station.system);
    }
    if (drag && !drag.regrabbed) this.drawBands(this.draggedBands, true);
    else if (this.waylines.some(({ a, b }) => movedAny(moved, [a, b]))) this.draw();
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.unsubscribeText();
    this.container.destroy({ children: true });
  }

  private build(): void {
    this.badgeLayer.removeChildren().forEach((c) => c.destroy({ children: true }));
    this.badges.length = 0;
    this.counts.clear();
    for (const station of this.stations.values()) {
      this.counts.set(station.network, (this.counts.get(station.network) ?? 0) + 1);
      this.badges.push({ station, badge: this.makeBadge(station) });
    }
  }

  private makeBadge(station: Waystation): Badge {
    const badge = new Badge(badgeGeometry(this.tier));
    badge.onPlateHover(this.hover, () => this.tip(station));
    this.badgeLayer.addChild(badge.root);
    return badge;
  }

  private point(id: number): { x: number; y: number } | undefined {
    const s = this.systems.get(id);
    return s && this.drawn.at(s);
  }

  /** Puts a badge where `system` draws; whether the document still holds it. */
  private stand({ root }: Badge, system: number): boolean {
    const s = this.systems.get(system);
    root.visible = s !== undefined;
    if (s) this.drawn.stand(root, s);
    return s !== undefined;
  }

  /** The station's own level, a plain waystation until the system's details have been read. */
  private levelOf(station: Waystation): string {
    const starbase = this.details.get(station.system)?.starbase;
    const level = starbase?.id === station.starbase ? starbase.level : "";
    const shown = isWaystationLevel(level, this.levels) ? level : UNREAD_LEVEL;
    return starbaseName(shown, this.levels, this.names);
  }

  private place(): void {
    const geo = badgeGeometry(this.tier);
    for (const { station, badge } of this.badges) {
      if (!this.stand(badge, station.system)) continue;
      badge.setScale(this.badgeScale, this.ringScale);
      badge.setLabel(geo, this.levelOf(station));
      badge.setIcon(null, geo.icon, BAND.color);
      const side = badgeSide(station.system, this.tier);
      badge.layout(geo, side, BAND.color, BADGE_RING_RADIUS * this.ringScale);
      badge.setPlated(this.tier === "none");
    }
  }

  private draw(): void {
    this.drawBands(this.bands, false);
    this.drawBands(this.draggedBands, true);
  }

  /** The bands with a dragged system at an end, or those with none. */
  private drawBands(g: Graphics, dragged: boolean): void {
    g.clear();
    for (const line of this.waylines) {
      if ((this.drawn.isDragged(line.a) || this.drawn.isDragged(line.b)) !== dragged) continue;
      const a = this.point(line.a);
      const b = this.point(line.b);
      if (!a || !b) continue;
      evenDashedLine(g, a, b, BAND.dash, BAND.gap);
      g.stroke({ color: BAND.color, alpha: BAND.alpha, width: BAND.width });
    }
  }

  private tip(station: Waystation): Tip | null {
    const s = this.systems.get(station.system);
    if (!s) return null;
    const stations = this.counts.get(station.network) ?? 0;
    return {
      title: this.levelOf(station),
      lines: [
        this.nodeName(s.name),
        t("map.waylines.network_line", {
          network: String(station.network),
          stations: msg("counts.waystation", { n: stations }),
        }),
      ],
    };
  }
}
