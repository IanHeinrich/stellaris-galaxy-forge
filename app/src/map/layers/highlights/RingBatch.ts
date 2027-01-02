import { type Circle, Container, Graphics, GraphicsContext } from "pixi.js";
import { FE_ZONE_RADIUS } from "../../../lib/scenario/feZone";
import type { Pt } from "../../../lib/geometry/pt";
import { ORIGIN_ALPHA } from "../../../lib/visual/style";
import { destroyChildren } from "../destroyChildren";
import { answerHover, type Tip } from "../hoverMarks";
import { KeyedPool } from "../KeyedPool";
import { markerScale } from "../MapLayer";
import type { DrawnPositions } from "../../drawnPositions";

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
  private readonly rings = new KeyedPool<number, Graphics>(() => this.make());
  private readonly scale: Pt = { x: 1, y: 1 };

  constructor(
    look: RingSpec | GraphicsContext,
    label: string,
    /** Raises the rings of dragged systems; null for rings that stay where the systems rest. */
    private readonly drawn: DrawnPositions | null,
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
    const ring = this.rings.get(id);
    if (!ring) return;
    ring.position.set(to.x, to.y);
    this.drawn?.raise(ring, id);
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
    this.drawn?.raise(ring, at.id);
    ring.scale.set(this.scale.x, this.scale.y);
    ring.alpha = alpha;
  }

  private make(): Graphics {
    const ring = new Graphics(this.shape);
    this.container.addChild(ring);
    const { hover } = this;
    if (hover) {
      ring.hitArea = hover.area;
      answerHover(ring, {
        tip: () => {
          const id = this.rings.keyOf(ring);
          return id === undefined ? null : hover.tip(id);
        },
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
  /** The marks of dragged zones, on their own so they can be drawn over the rest. */
  readonly dragged: Graphics;
  private centres: readonly Pt[] = [];
  private draggedCentres: readonly Pt[] = [];
  private camScale = 1;

  constructor(
    private readonly spec: Pick<RingSpec, "color" | "width" | "alpha">,
    label: string,
    private readonly drawn: DrawnPositions,
  ) {
    this.graphics = new Graphics({ label });
    this.dragged = new Graphics({ label: `${label}.dragged` });
  }

  /** Marks the zones of the anchors `zones` names, each at its zone's centre. */
  place(zones: readonly RingAt[]): void {
    const isDragged = ({ id }: RingAt) => this.drawn.isDragged(id);
    this.centres = zones.filter((zone) => !isDragged(zone));
    this.draggedCentres = zones.filter(isDragged);
    this.drawn.front.put(this.dragged, this.draggedCentres.length > 0);
    this.draw();
  }

  destroy(): void {
    this.graphics.destroy();
    this.dragged.destroy();
  }

  setCamScale(camScale: number): void {
    if (camScale === this.camScale) return;
    this.camScale = camScale;
    if (this.centres.length + this.draggedCentres.length > 0) this.draw();
  }

  private draw(): void {
    this.drawRound(this.graphics, this.centres);
    this.drawRound(this.dragged, this.draggedCentres);
  }

  private drawRound(g: Graphics, centres: readonly Pt[]): void {
    g.clear();
    if (centres.length === 0) return;
    const unit = markerScale(this.camScale) / this.camScale;
    const radius = FE_ZONE_RADIUS + ZONE_MARK_GAP * unit;
    for (const c of centres) g.circle(c.x, c.y, radius);
    g.stroke({ color: this.spec.color, width: this.spec.width * unit, alpha: this.spec.alpha });
  }
}
