import { BitmapText, Container, type FederatedPointerEvent, Graphics, TextStyle } from "pixi.js";
import type { FeKind } from "../../generated/FeKind";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SystemNode } from "../../generated/SystemNode";
import { linkedTo, takesCustomLinks } from "../../lib/scenario/feLinks";
import {
  HOME_STAR_RADIUS,
  SATELLITE_RADIUS,
  SPAWN_GHOST_ALPHA_FRACTION,
  spawnSatellites,
} from "../../lib/scenario/feSpawnGhosts";
import { FE_ZONE_RADIUS, feKindLabel, feZoneCentre } from "../../lib/scenario/feZone";
import { onTextChange, t, type MessageKey } from "../../lib/i18n";
import { FE_ZONE_COLOR, GHOST_ALPHA, MAP_FONT } from "../../lib/visual/style";
import type { Camera } from "../Camera";
import { OwnedTooltip } from "../ownedTooltip";
import type { MoveGhost } from "../moveGhosts";
import { FE_ZONE_RING_HIT_PX } from "../picking/zones";
import { EMPTY_CONTEXT, type RenderContext, type Systems } from "../RenderContext";
import { type LaneStyle, laneStyleAt, tinted } from "./LanesLayer";
import { dashedCircle, dashedLine } from "./dashes";
import type { DragState, MapLayer } from "./MapLayer";

/** The zones' hue: a magenta no other layer uses, so a ring reads as the mod's, not the game's. */
const RING = { color: FE_ZONE_COLOR, alpha: 0.75 };
/** The ring whose anchor is selected: the same hue, filled and fully drawn. */
const SELECTED_RING = { color: 0xf5d0fe, alpha: 1 };
const SELECTED_FILL = { color: FE_ZONE_COLOR, alpha: 0.12 };
const DASHES = 32;

/** What the tooltip adds for a zone the mod offered rather than the user placed. */
export const AUTOMATIC_NOTE: MessageKey = "map.fe_zone.automatic";

/** One shared instance: PixiJS keys a stroked dynamic bitmap font by the style object. */
const TAG_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: 9,
  fontWeight: "700",
  fill: 0xf5d0fe,
});

const NO_GHOSTS: ReadonlyMap<number, MoveGhost> = new Map();

/** The ring band about the graphics' own origin, in world units; the disc inside is not a hit. */
class RingBand {
  band = FE_ZONE_RING_HIT_PX;

  contains(x: number, y: number): boolean {
    return Math.abs(Math.hypot(x, y) - FE_ZONE_RADIUS) <= this.band;
  }
}

/** How much of each dash step is drawn, on the ring and on the tie to its anchor. */
const DASH_FRACTION = 0.6;
/** One dash step along the tie, in world units: the ring's own arc step, so both read alike. */
const TIE_DASH_STEP = (Math.PI * 2 * FE_ZONE_RADIUS) / DASHES;
/** The tie from the anchor system to its ring: there to be found, not to be read as a lane. */
const TIE = { color: RING.color, alpha: 0.3 };
/** How far the lanes to a zone's linked systems lean from the lanes' own hue toward the ring's. */
const LINK_TINT = 0.35;

/**
 * The lanes the mod will lay from each linked system to the ring, in the lanes' own look with a
 * hint of the ring's colour, drawn about the centre. A system inside the ring gets none: the core
 * refuses a ring over a system.
 */
function drawLinks(
  g: Graphics,
  linked: ReadonlyArray<{ x: number; y: number }>,
  style: LaneStyle,
): void {
  g.clear();
  for (const at of linked) {
    const d = Math.hypot(at.x, at.y);
    if (d <= FE_ZONE_RADIUS) continue;
    const t = FE_ZONE_RADIUS / d;
    g.moveTo(at.x * t, at.y * t).lineTo(at.x, at.y);
  }
  g.stroke({ ...style, pixelLine: true });
}

/** The links' look at `camScale`: the lanes' own, quantised by zoom, leaning toward the ring's hue. */
function linkStyleAt(camScale: number): LaneStyle {
  return tinted(laneStyleAt(camScale), RING.color, LINK_TINT);
}

/** The ring and the line back to the anchor, drawn about the centre. */
function draw(g: Graphics, anchorDx: number, anchorDy: number, selected: boolean): void {
  g.clear();
  if (selected) g.circle(0, 0, FE_ZONE_RADIUS).fill(SELECTED_FILL);
  dashedCircle(g, 0, 0, FE_ZONE_RADIUS, DASHES, DASH_FRACTION);
  g.stroke({ ...(selected ? SELECTED_RING : RING), pixelLine: true });
  const d = Math.hypot(anchorDx, anchorDy);
  if (d > FE_ZONE_RADIUS) {
    const t = FE_ZONE_RADIUS / d;
    const ink = TIE_DASH_STEP * DASH_FRACTION;
    const from = { x: anchorDx, y: anchorDy };
    dashedLine(g, from, { x: anchorDx * t, y: anchorDy * t }, ink, TIE_DASH_STEP - ink, true);
    g.stroke({ ...TIE, pixelLine: true });
  }
}

/** Only a scenario written for the mod carries zones the map should draw. */
function drawn(ctx: RenderContext): boolean {
  return ctx.paintLayer;
}

/** The centre text: the ring's name, and the kind's full label below it unless it is random. */
function centreText(kind: FeKind): string {
  const title = t("map.fe_zone.title");
  return kind === "random"
    ? title
    : t("map.fe_zone.centre_with_kind", { title, kind: feKindLabel(kind) });
}

/**
 * The zone's ghost system, stable for a given anchor id: a hollow home star at the centre and
 * the kind's satellites, each joined by a faint ghost lane to the home or to its parent.
 */
function drawSpawnGhosts(g: Graphics, id: number, kind: FeKind): void {
  g.clear();
  const satellites = spawnSatellites(id, kind);
  for (const { x, y, from } of satellites) g.moveTo(from.x, from.y).lineTo(x, y);
  g.stroke({ color: RING.color, alpha: 1, pixelLine: true });
  for (const at of satellites) g.circle(at.x, at.y, SATELLITE_RADIUS).fill(RING.color);
  g.circle(0, 0, HOME_STAR_RADIUS).stroke({ color: RING.color, alpha: 1, pixelLine: true });
}

/** Paint a Galaxy's fallen empire zones: each anchor's ring, tie, tag, spawn ghosts and links. */
export class FeZonesLayer implements MapLayer {
  readonly id = "feZones" as const;
  readonly container = new Container();
  private readonly rings = new Map<number, Graphics>();
  private readonly bands = new Map<number, RingBand>();
  private readonly linksContainer = new Container({ label: "links", eventMode: "none" });
  private readonly links = new Map<number, Graphics>();
  private readonly freeLinks: Graphics[] = [];
  /** The systems each anchor's lines are drawn from, so a change to one redraws the anchor. */
  private readonly linkedIds = new Map<number, number[]>();
  private readonly spawnGhostsContainer = new Container({
    label: "spawnGhosts",
    eventMode: "none",
  });
  private readonly spawnGhosts = new Map<number, Graphics>();
  private readonly freeSpawnGhosts: Graphics[] = [];
  private readonly tagsContainer = new Container({ label: "tags" });
  private readonly tags = new Map<number, BitmapText>();
  private readonly freeTags: BitmapText[] = [];
  private ctx: RenderContext = EMPTY_CONTEXT;
  private systems: Systems = EMPTY_CONTEXT.systems;
  private ghosts: ReadonlyMap<number, MoveGhost> = NO_GHOSTS;
  private selection: ReadonlySet<number> = new Set();
  private hovered: number | null = null;
  private readonly tip = new OwnedTooltip();
  private camScale = 1;
  private linkStyle = linkStyleAt(1);
  private readonly scale = { x: 1, y: 1 };
  private readonly unsubscribeText = onTextChange(() => this.replaceAll());

  constructor() {
    this.container.eventMode = "passive";
    this.container.addChild(this.linksContainer);
    this.container.addChild(this.spawnGhostsContainer);
    this.container.addChild(this.tagsContainer);
  }

  rebuild(ctx: RenderContext): void {
    const prev = this.ctx;
    this.ctx = ctx;
    this.systems = ctx.systems;
    if (ctx.galaxy === prev.galaxy && drawn(ctx) === drawn(prev)) return;
    for (const id of [...this.rings.keys()]) {
      if (!ctx.systems.has(id)) this.remove(id);
    }
    for (const s of ctx.systems.values()) this.place(s);
  }

  applyDelta(d: GalaxyDelta): void {
    for (const id of d.removed ?? []) this.remove(id);
    for (const s of d.systems) this.place(s);
    const touched = new Set([...(d.removed ?? []), ...d.systems.map((s) => s.id)]);
    for (const id of this.anchorsLinkedFrom(touched, d.systems)) {
      const anchor = this.systems.get(id);
      if (anchor && !touched.has(id)) this.place(anchor);
    }
  }

  onViewport(cam: Camera): void {
    cam.childScale(1, this.scale);
    for (const tag of this.tags.values()) tag.scale.set(this.scale.x, this.scale.y);
    if (cam.scale === this.camScale) return;
    this.camScale = cam.scale;
    for (const band of this.bands.values()) band.band = FE_ZONE_RING_HIT_PX / cam.scale;
    const style = linkStyleAt(cam.scale);
    if (style.color === this.linkStyle.color && style.alpha === this.linkStyle.alpha) return;
    this.linkStyle = style;
    for (const id of this.links.keys()) {
      const anchor = this.systems.get(id);
      if (anchor?.fe_zone)
        this.placeLinks(
          anchor,
          feZoneCentre(this.ghosts.get(id) ?? anchor, anchor.fe_zone),
          this.links.get(id)!.alpha,
        );
    }
  }

  /** A dragged anchor's ring follows its ghost, dimmed; a dragged linked system takes its line along. */
  setDragState(drag: DragState | null): void {
    const byId = drag?.byId ?? NO_GHOSTS;
    const affected = new Set([...this.ghosts.keys(), ...byId.keys()]);
    this.ghosts = byId;
    for (const id of this.anchorsLinkedFrom(affected, [])) affected.add(id);
    for (const id of affected) {
      const s = this.systems.get(id);
      if (s) this.place(s);
    }
  }

  setSelection(ids: readonly number[]): void {
    const previous = this.selection;
    this.selection = new Set(ids);
    for (const id of [...this.rings.keys()]) {
      if (previous.has(id) === this.selection.has(id)) continue;
      const s = this.systems.get(id);
      if (s) this.place(s);
    }
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.unsubscribeText();
    this.container.destroy({ children: true });
  }

  /** Draws every ring again, so the tags read in the language now shown. */
  private replaceAll(): void {
    for (const id of [...this.rings.keys()]) {
      const s = this.systems.get(id);
      if (s) this.place(s);
    }
  }

  private place(s: SystemNode): void {
    const zone = s.fe_zone;
    if (zone === null || !drawn(this.ctx)) {
      this.remove(s.id);
      return;
    }
    let g = this.rings.get(s.id);
    if (!g) {
      g = this.makeRing(s.id);
      this.rings.set(s.id, g);
    }
    const ghost = this.ghosts.get(s.id);
    const at = ghost ?? s;
    const centre = feZoneCentre(at, zone);
    draw(g, at.x - centre.x, at.y - centre.y, this.selection.has(s.id));
    g.position.set(centre.x, centre.y);
    g.alpha = ghost || !zone.preferred ? GHOST_ALPHA : 1;
    this.placeSpawnGhosts(s.id, zone.kind, centre, g.alpha);
    this.placeTag(s.id, centreText(zone.kind), centre, g.alpha);
    this.placeLinks(s, centre, g.alpha);
  }

  /**
   * The anchors whose lines a change to `ids` moves: those drawn from one of them, and those
   * `changed` now links to.
   */
  private anchorsLinkedFrom(ids: ReadonlySet<number>, changed: readonly SystemNode[]): Set<number> {
    const anchors = new Set<number>();
    for (const [anchor, linked] of this.linkedIds) {
      if (linked.some((id) => ids.has(id))) anchors.add(anchor);
    }
    const wanted = new Set(changed.flatMap((s) => s.fe_link.to));
    if (wanted.size > 0) {
      for (const s of this.systems.values()) {
        if (takesCustomLinks(s) && wanted.has(s.fe_link.id as number)) anchors.add(s.id);
      }
    }
    return anchors;
  }

  private placeLinks(anchor: SystemNode, centre: { x: number; y: number }, alpha: number): void {
    const linked = takesCustomLinks(anchor) ? linkedTo(anchor, this.systems) : [];
    if (linked.length === 0) {
      this.releaseLinks(anchor.id);
      return;
    }
    let g = this.links.get(anchor.id);
    if (!g) {
      g = this.freeLinks.pop() ?? new Graphics();
      g.visible = true;
      this.linksContainer.addChild(g);
      this.links.set(anchor.id, g);
    }
    const ends = linked.map((s) => {
      const at = this.ghosts.get(s.id) ?? s;
      return { x: at.x - centre.x, y: at.y - centre.y };
    });
    drawLinks(g, ends, this.linkStyle);
    g.position.set(centre.x, centre.y);
    g.alpha = alpha;
    this.linkedIds.set(
      anchor.id,
      linked.map((s) => s.id),
    );
  }

  private releaseLinks(id: number): void {
    this.linkedIds.delete(id);
    const g = this.links.get(id);
    if (!g) return;
    this.links.delete(id);
    g.visible = false;
    this.freeLinks.push(g);
  }

  private placeSpawnGhosts(
    id: number,
    kind: FeKind,
    at: { x: number; y: number },
    ringAlpha: number,
  ): void {
    let g = this.spawnGhosts.get(id);
    if (!g || g.label !== kind) {
      g ??= this.freeSpawnGhosts.pop() ?? this.makeSpawnGhosts();
      g.label = kind;
      drawSpawnGhosts(g, id, kind);
      g.visible = true;
      this.spawnGhostsContainer.addChild(g);
      this.spawnGhosts.set(id, g);
    }
    g.position.set(at.x, at.y);
    g.alpha = ringAlpha * SPAWN_GHOST_ALPHA_FRACTION;
  }

  private makeSpawnGhosts(): Graphics {
    const g = new Graphics();
    g.eventMode = "none";
    return g;
  }

  private releaseSpawnGhosts(id: number): void {
    const g = this.spawnGhosts.get(id);
    if (!g) return;
    this.spawnGhosts.delete(id);
    g.visible = false;
    this.freeSpawnGhosts.push(g);
  }

  private placeTag(id: number, text: string, at: { x: number; y: number }, alpha: number): void {
    let tag = this.tags.get(id);
    if (!tag) {
      tag = this.freeTags.pop() ?? this.makeTag();
      tag.visible = true;
      this.tagsContainer.addChild(tag);
      this.tags.set(id, tag);
    }
    if (tag.text !== text) tag.text = text;
    tag.position.set(at.x, at.y);
    tag.alpha = alpha;
    tag.scale.set(this.scale.x, this.scale.y);
  }

  private makeTag(): BitmapText {
    const tag = new BitmapText({ text: "", style: TAG_STYLE });
    tag.anchor.set(0.5);
    return tag;
  }

  private releaseTag(id: number): void {
    const tag = this.tags.get(id);
    if (!tag) return;
    this.tags.delete(id);
    tag.visible = false;
    this.freeTags.push(tag);
  }

  private makeRing(id: number): Graphics {
    const g = new Graphics();
    const band = new RingBand();
    band.band = FE_ZONE_RING_HIT_PX / this.camScale;
    this.bands.set(id, band);
    g.eventMode = "static";
    g.cursor = "move";
    g.hitArea = band;
    g.on("pointerover", (e: FederatedPointerEvent) => this.hover(id, e.global));
    g.on("pointerout", () => this.unhover(id));
    this.container.addChildAt(g, 0);
    return g;
  }

  private hover(id: number, at: { x: number; y: number }): void {
    const s = this.systems.get(id);
    if (!s || s.fe_zone === null) return;
    this.hovered = id;
    const name = this.ctx.nodeName(s.name);
    const line = {
      kind: feKindLabel(s.fe_zone.kind),
      system: name === "" ? t("core.entity.system", { id: String(s.id) }) : name,
      note: t("map.fe_zone.note"),
      automatic: t(AUTOMATIC_NOTE),
    };
    this.tip.show({
      x: at.x,
      y: at.y,
      title: t("map.fe_zone.title"),
      lines: [
        t(s.fe_zone.preferred ? "map.fe_zone.tip_line" : "map.fe_zone.tip_line_automatic", line),
      ],
    });
  }

  private unhover(id: number): void {
    if (this.hovered !== id) return;
    this.hovered = null;
    this.tip.hide();
  }

  private remove(id: number): void {
    const g = this.rings.get(id);
    if (!g) return;
    this.unhover(id);
    g.destroy();
    this.rings.delete(id);
    this.bands.delete(id);
    this.releaseTag(id);
    this.releaseSpawnGhosts(id);
    this.releaseLinks(id);
  }
}
