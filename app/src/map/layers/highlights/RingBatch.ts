import { type Circle, Container, Graphics, GraphicsContext } from "pixi.js";
import { FE_ZONE_RADIUS } from "../../../lib/scenario/feZone";
import type { Pt } from "../../../lib/geometry/pt";
import { ORIGIN_ALPHA } from "../../../lib/visual/style";
import { destroyChildren } from "../destroyChildren";
import { HoverTips, type Tip } from "../HoverTips";
import { KeyedPool } from "../KeyedPool";
import { markerScale } from "../MapLayer";

/** One kind of ring: its colour, its radius in marker units, and its stroke. */
export interface RingSpec {
  color: number;
  radius: number;
  width: number;
  alpha: number;
  /** The part of the ring drawn, in radians as `arc` takes them; the whole ring without it. */
  arc?: { start: number; end: number };
}

/** One ring of a batch: what it stands for, and where. */
export interface RingAt extends Pt {
  readonly id: number;
}

/** What the pointer finds on a ring: the area that answers it, and what the ring of `id` says. */
export interface RingHover {
  readonly area: Circle;
  tip(id: number): Tip | null;
}

function ringShape(spec: RingSpec): GraphicsContext {
  const shape = new GraphicsContext();
  const { arc, radius } = spec;
  if (arc) {
    shape
      .moveTo(radius * Math.cos(arc.start), radius * Math.sin(arc.start))
      .arc(0, 0, radius, arc.start, arc.end);
  } else {
    shape.circle(0, 0, radius);
  }
  return shape.stroke({ color: spec.color, width: spec.width, alpha: spec.alpha });
}

/** Spare rings kept past what a placement needs before the rest are destroyed. */
const SPARE_RINGS = 256;

/**
 * Identical rings around any number of points, some of them dimmed: one shape shared by every
 * ring, so a zoom only rescales them and a placement only moves them.
 */
export class RingBatch {
  readonly container: Container;
  private readonly shape: GraphicsContext;
  private readonly tips = new HoverTips();
  private readonly rings = new KeyedPool<number, Graphics>(
    () => this.make(),
    (ring) => this.tips.leave(ring),
  );
  private readonly scale: Pt = { x: 1, y: 1 };

  constructor(
    look: RingSpec | GraphicsContext,
    label: string,
    private readonly hover: RingHover | null = null,
  ) {
    this.container = new Container({ label });
    this.shape = look instanceof GraphicsContext ? look : ringShape(look);
  }

  place(bright: readonly RingAt[], dimmed: readonly RingAt[] = []): void {
    this.rings.keep(new Set([...bright, ...dimmed].map((at) => at.id)));
    for (const at of bright) this.put(at, 1);
    for (const at of dimmed) this.put(at, ORIGIN_ALPHA);
    destroyChildren(this.container, new Set(this.rings.takeSpares(SPARE_RINGS)));
  }

  /** Moves the ring of `id` alone, if there is one. */
  move(id: number, to: Pt): void {
    this.rings.get(id)?.position.set(to.x, to.y);
  }

  setScale(scale: Pt): void {
    if (scale.x === this.scale.x && scale.y === this.scale.y) return;
    this.scale.x = scale.x;
    this.scale.y = scale.y;
    for (const ring of this.rings.values()) ring.scale.set(scale.x, scale.y);
  }

  destroy(): void {
    this.container.destroy({ children: true });
    this.shape.destroy();
  }

  private put(at: RingAt, alpha: number): void {
    const ring = this.rings.take(at.id);
    ring.position.set(at.x, at.y);
    ring.scale.set(this.scale.x, this.scale.y);
    ring.alpha = alpha;
  }

  private make(): Graphics {
    const ring = new Graphics(this.shape);
    this.container.addChild(ring);
    const { hover } = this;
    if (hover) {
      ring.eventMode = "static";
      ring.cursor = "help";
      ring.hitArea = hover.area;
      this.tips.watch(ring, () => {
        const id = this.rings.keyOf(ring);
        return id === undefined ? null : hover.tip(id);
      });
    }
    return ring;
  }
}

/** How far outside a zone's own ring its mark sits, in marker units. */
const ZONE_MARK_GAP = 4;

/**
 * Rings just outside fallen empire zones' own rings: sized in world units to keep to the zone at
 * any zoom, stroked as wide on screen as a `RingBatch` ring of the same spec.
 */
export class ZoneMarks {
  readonly graphics: Graphics;
  private centres: readonly Pt[] = [];
  private camScale = 1;

  constructor(
    private readonly spec: Pick<RingSpec, "color" | "width" | "alpha">,
    label: string,
  ) {
    this.graphics = new Graphics({ label });
  }

  place(centres: readonly Pt[]): void {
    this.centres = centres;
    this.draw();
  }

  setCamScale(camScale: number): void {
    if (camScale === this.camScale) return;
    this.camScale = camScale;
    if (this.centres.length > 0) this.draw();
  }

  private draw(): void {
    const g = this.graphics;
    g.clear();
    if (this.centres.length === 0) return;
    const unit = markerScale(this.camScale) / this.camScale;
    const radius = FE_ZONE_RADIUS + ZONE_MARK_GAP * unit;
    for (const c of this.centres) g.circle(c.x, c.y, radius);
    g.stroke({ color: this.spec.color, width: this.spec.width * unit, alpha: this.spec.alpha });
  }
}
