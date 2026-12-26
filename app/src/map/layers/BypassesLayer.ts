import { Circle, Container, type FederatedPointerEvent, Graphics } from "pixi.js";
import type { BypassLink } from "../../generated/BypassLink";
import { onTextChange, t, type MessageKey } from "../../lib/i18n";
import type { Camera } from "../Camera";
import { type BypassKinds, bypassIconKey, RELAY_BYPASS } from "../../lib/details/icons";
import { bypassName } from "../../lib/details/labels";
import { labelTier } from "../../lib/visual/labels";
import { badgeGeometry, badgeSide } from "../../lib/visual/specialStyle";
import { WORMHOLE_COLOR } from "../../lib/visual/style";
import { onTextures } from "../../lib/visual/textures";
import { useLGateStore } from "../../store/galaxy/lgateStore";
import { OwnedTooltip } from "../ownedTooltip";
import { lgateOutcomeLine } from "../../lib/lgate";
import { EMPTY_CONTEXT, type RenderContext, type Systems } from "../RenderContext";
import { DrawnPositions, type DrawnChange } from "../drawnPositions";
import { Badge, badgeTexture, otherSide, BADGE_RING_RADIUS } from "./badge";
import { dashedLine } from "./dashes";
import { markerScale, type MapLayer } from "./MapLayer";

const WORMHOLE = { color: WORMHOLE_COLOR, alpha: 0.8, dash: 5, gap: 4 };
const GATEWAY: { color: number; icon: string; label: MessageKey; ruined: MessageKey } = {
  color: 0x38bdf8,
  icon: "gateway",
  label: "map.bypasses.gateway",
  ruined: "map.bypasses.gateway_ruined",
};
const LGATE: { color: number; icon: string; label: MessageKey } = {
  color: 0x22d3ee,
  icon: "lgate",
  label: "map.bypasses.l_gate",
};
const OTHER = { color: 0xa3e635, size: 3.5, width: 1.5, alpha: 0.85 };
/** Late game nearly every system has a relay, so its marker stays in the background. */
const RELAY = { ...OTHER, kind: RELAY_BYPASS, width: 1, alpha: 0.2 };
/** Marker centre relative to the star, in marker units, so it clears the star and its rings. */
const OFFSET = { x: 12, y: -12 };
/** The marker's own hit area, around its offset centre, clear of the star's own hover and drag. */
const HIT = new Circle(OFFSET.x, OFFSET.y, OTHER.size + 2.5);

type Marker = Extract<BypassLink, { type: "other" }>;
type Badged = Extract<BypassLink, { type: "gateway" } | { type: "l_gate" }>;

interface BadgeStyle {
  color: number;
  label: MessageKey;
  icon: string | null;
}

function badgeStyle(link: Badged, kinds: BypassKinds): BadgeStyle {
  if (link.type === "l_gate") {
    return {
      color: LGATE.color,
      label: LGATE.label,
      icon: bypassIconKey(LGATE.icon, kinds),
    };
  }
  return {
    color: GATEWAY.color,
    label: link.active ? GATEWAY.label : GATEWAY.ruined,
    icon: bypassIconKey(GATEWAY.icon, kinds),
  };
}

function drawMarker(g: Graphics, kind: string): void {
  const { x, y } = OFFSET;
  const style = kind === RELAY.kind ? RELAY : OTHER;
  const s = style.size;
  g.clear()
    .rect(x - s, y - s, s * 2, s * 2)
    .stroke({ color: style.color, width: style.width, alpha: style.alpha });
}

interface BadgeEntry {
  link: Badged;
  style: BadgeStyle;
  /** How many badges on this star come before it, so they stack instead of overlapping. */
  slot: number;
  badge: Badge;
}

/**
 * Wormhole pairs as dashed hairlines between their systems, a badge (ring on the star, plate
 * with icon and label beside it) on every gateway and L-Gate, and a screen-sized marker beside
 * every system with some other bypass. Both give way to the details row's own bypass icons once
 * that shows.
 */
export class BypassesLayer implements MapLayer {
  readonly id = "bypasses" as const;
  readonly container = new Container();
  private readonly lines = new Graphics({ label: "lines" });
  private readonly markerLayer = new Container({ label: "markers" });
  private readonly badgeLayer = new Container({ label: "badges" });
  private readonly markers: Array<{ link: Marker; g: Graphics }> = [];
  private readonly badges: BadgeEntry[] = [];
  private wormholes: Array<{ a: number; b: number }> = [];
  private galaxy = EMPTY_CONTEXT.galaxy;
  private lgate = EMPTY_CONTEXT.lgate;
  private systems: Systems = EMPTY_CONTEXT.systems;
  private bypasses = EMPTY_CONTEXT.bypasses;
  private bypassKinds = EMPTY_CONTEXT.bypassKinds;
  private nodeName = EMPTY_CONTEXT.nodeName;
  private readonly scale = { x: 1, y: 1 };
  private readonly badgeScale = { x: 1, y: 1 };
  private ringScale = 1;
  private tier = labelTier(0);
  private detailsShown = true;
  private hovered: Badged | null = null;
  private hoveredMarker: Marker | null = null;
  private readonly badgeTip = new OwnedTooltip();
  private readonly markerTip = new OwnedTooltip();
  private readonly unsubscribeText = onTextChange(() => this.placeBadges());
  private readonly unsubscribeTextures = onTextures((keys) => this.onTexturesLanded(keys));

  constructor(private readonly drawn: DrawnPositions) {
    this.container.addChild(this.lines, this.markerLayer, this.badgeLayer);
  }

  rebuild(ctx: RenderContext): void {
    const loaded =
      ctx.galaxy !== this.galaxy ||
      ctx.bypasses !== this.bypasses ||
      ctx.bypassKinds !== this.bypassKinds;
    this.galaxy = ctx.galaxy;
    this.lgate = ctx.lgate;
    this.systems = ctx.systems;
    this.nodeName = ctx.nodeName;
    if (!loaded) return;
    this.bypasses = ctx.bypasses;
    this.bypassKinds = ctx.bypassKinds;
    this.markerLayer.removeChildren().forEach((c) => c.destroy());
    this.badgeLayer.removeChildren().forEach((c) => c.destroy({ children: true }));
    this.markers.length = 0;
    this.badges.length = 0;
    this.hovered = null;
    this.hoveredMarker = null;
    this.badgeTip.hide();
    this.markerTip.hide();
    this.wormholes = [];
    const slots = new Map<number, number>();
    for (const link of ctx.bypasses) {
      if (link.type === "wormhole") {
        this.wormholes.push({ a: link.a, b: link.b });
      } else if (link.type === "other") {
        this.markers.push({ link, g: this.makeMarker(link) });
      } else {
        const slot = slots.get(link.system) ?? 0;
        slots.set(link.system, slot + 1);
        this.badges.push({
          link,
          style: badgeStyle(link, this.bypassKinds),
          slot,
          badge: this.makeBadge(link),
        });
      }
    }
    this.placeMarkers();
    this.placeBadges();
    this.drawLines();
  }

  applyDelta(): void {
    this.placeMarkers();
    this.placeBadges();
    this.drawLines();
  }

  onViewport(cam: Camera): void {
    cam.childScale(markerScale(cam.scale), this.scale);
    for (const { g } of this.markers) g.scale.set(this.scale.x, this.scale.y);
    cam.childScale(1, this.badgeScale);
    this.ringScale = markerScale(cam.scale);
    for (const { badge } of this.badges) badge.setScale(this.badgeScale, this.ringScale);
    const tier = labelTier(cam.scale);
    if (tier !== this.tier) {
      this.tier = tier;
      this.showOverlays();
      this.placeBadges();
    }
  }

  onDrawn({ moved }: DrawnChange): void {
    if (moved.size === 0) return;
    this.placeMarkers();
    this.placeBadges();
    this.drawLines();
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  setDetailsShown(shown: boolean): void {
    this.detailsShown = shown;
    this.showOverlays();
  }

  destroy(): void {
    this.unsubscribeText();
    this.unsubscribeTextures();
    this.container.destroy({ children: true });
  }

  /** The small markers give way to the details row; a badge keeps its star at every zoom. */
  private showOverlays(): void {
    this.markerLayer.visible = !(this.detailsShown && this.tier !== "none");
    this.badgeLayer.visible = true;
  }

  private placeMarkers(): void {
    for (const { link, g } of this.markers) {
      const s = this.systems.get(link.system);
      g.visible = s !== undefined;
      if (s) g.position.set(s.x, this.drawn.y(s));
    }
  }

  private makeMarker(link: Marker): Graphics {
    const marker = new Graphics();
    drawMarker(marker, link.kind);
    marker.scale.set(this.scale.x, this.scale.y);
    marker.eventMode = "static";
    marker.cursor = "help";
    marker.hitArea = HIT;
    marker.on("pointerover", (e: FederatedPointerEvent) => this.hoverMarker(link, e.global));
    marker.on("pointerout", () => this.unhoverMarker(link));
    this.markerLayer.addChild(marker);
    return marker;
  }

  private makeBadge(link: Badged): Badge {
    const badge = new Badge(badgeGeometry(this.tier));
    badge.onPlateHover(
      (at) => this.hover(link, at),
      () => this.unhover(link),
    );
    this.badgeLayer.addChild(badge.root);
    return badge;
  }

  private onTexturesLanded(keys: string[]): void {
    const settled = new Set(keys);
    if (this.badges.some(({ style }) => style.icon !== null && settled.has(style.icon))) {
      this.placeBadges();
    }
  }

  private placeBadges(): void {
    const geo = badgeGeometry(this.tier);
    for (const { link, style, slot, badge } of this.badges) {
      const s = this.systems.get(link.system);
      badge.root.visible = s !== undefined;
      if (!s) continue;
      badge.root.position.set(s.x, this.drawn.y(s));
      badge.setScale(this.badgeScale, this.ringScale);
      badge.setLabel(geo, t(style.label));
      badge.setIcon(style.icon === null ? null : badgeTexture(style.icon), geo.icon, style.color);
      const side = otherSide(badgeSide(link.system, this.tier));
      badge.layout(geo, side, style.color, BADGE_RING_RADIUS * this.ringScale, slot);
    }
  }

  private hover(link: Badged, at: { x: number; y: number }): void {
    const s = this.systems.get(link.system);
    if (!s) return;
    this.hovered = link;
    const lines = [this.nodeName(s.name)];
    const lgate = this.lgate;
    if (link.type === "l_gate" && lgate && useLGateStore.getState().revealed) {
      lines.push(lgateOutcomeLine(lgate));
    }
    this.badgeTip.show({
      x: at.x,
      y: at.y,
      title: t(badgeStyle(link, this.bypassKinds).label),
      lines,
    });
  }

  private unhover(link: Badged): void {
    if (this.hovered !== link) return;
    this.hovered = null;
    this.badgeTip.hide();
  }

  private hoverMarker(link: Marker, at: { x: number; y: number }): void {
    const s = this.systems.get(link.system);
    if (!s) return;
    this.hoveredMarker = link;
    this.markerTip.show({
      x: at.x,
      y: at.y,
      title: bypassName(link.kind),
      lines:
        link.kind === "wormhole"
          ? [t("map.bypasses.wormhole_alone_note"), this.nodeName(s.name)]
          : [this.nodeName(s.name)],
    });
  }

  private unhoverMarker(link: Marker): void {
    if (this.hoveredMarker !== link) return;
    this.hoveredMarker = null;
    this.markerTip.hide();
  }

  private drawLines(): void {
    const g = this.lines;
    g.clear();
    let any = false;
    for (const { a, b } of this.wormholes) {
      const sa = this.systems.get(a);
      const sb = this.systems.get(b);
      if (!sa || !sb) continue;
      dashedLine(g, this.drawn.at(sa), this.drawn.at(sb), WORMHOLE.dash, WORMHOLE.gap);
      any = true;
    }
    if (any) g.stroke({ color: WORMHOLE.color, alpha: WORMHOLE.alpha, pixelLine: true });
  }
}
