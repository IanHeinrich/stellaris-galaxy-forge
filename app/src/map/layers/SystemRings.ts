import type { Container } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { Pt } from "../../lib/geometry/pt";
import { feZoneCentre } from "../../lib/scenario/feZone";
import type { Camera } from "../Camera";
import { type DrawnChange, type DrawnPositions, movedAny } from "../drawnPositions";
import { EMPTY_CONTEXT, type RenderContext, type Systems } from "../RenderContext";
import {
  type RingAt,
  RingBatch,
  type RingHover,
  type RingSpec,
  ZoneMarks,
} from "./highlights/RingBatch";
import { markerScale } from "./MapLayer";

/** One kind of ring: its look, and the systems that wear it. */
export interface RingsRound {
  readonly spec: RingSpec;
  readonly systems: Iterable<number>;
  /** Rings a system that anchors a fallen empire zone round its zone. */
  readonly onZones?: boolean;
}

interface Kind {
  systems: ReadonlySet<number>;
  onZones: boolean;
  readonly batch: RingBatch;
  readonly zones: ZoneMarks;
}

/**
 * Rings round systems, for a layer that marks some: a batch per kind of ring, each ring where its
 * system draws. The layer says which systems wear which ring, and passes on what the map tells it.
 */
export class SystemRings {
  private readonly kinds = new Map<string, Kind>();
  private galaxy = EMPTY_CONTEXT.galaxy;
  private systems: Systems = EMPTY_CONTEXT.systems;
  private readonly scale: Pt = { x: 1, y: 1 };
  private camScale = 1;

  constructor(
    private readonly parent: Container,
    private readonly labelPrefix: string,
    private readonly drawn: DrawnPositions,
    private readonly hover: RingHover | null = null,
  ) {}

  rebuild(ctx: RenderContext): void {
    const loaded = ctx.galaxy !== this.galaxy;
    this.galaxy = ctx.galaxy;
    this.systems = ctx.systems;
    if (loaded) for (const kind of this.kinds.values()) this.place(kind);
  }

  applyDelta(d: GalaxyDelta): void {
    const touched = new Set([...d.systems.map((s) => s.id), ...(d.removed ?? [])]);
    for (const kind of this.kinds.values()) {
      if (movedAny(kind.systems, touched)) this.place(kind);
    }
  }

  onViewport(cam: Camera): void {
    cam.childScale(markerScale(cam.scale), this.scale);
    this.camScale = cam.scale;
    for (const { batch, zones } of this.kinds.values()) {
      batch.setScale(this.scale);
      zones.setCamScale(cam.scale);
    }
  }

  onDrawn({ moved }: DrawnChange): void {
    for (const kind of this.kinds.values()) {
      if (kind.onZones && movedAny(kind.systems, moved)) {
        this.place(kind);
        continue;
      }
      for (const id of moved) {
        const s = kind.systems.has(id) ? this.systems.get(id) : undefined;
        if (s) kind.batch.move(id, this.drawn.at(s));
      }
    }
  }

  /** Rings the systems of `round` as the kind `key`, whose look stays what it was first given. */
  set(key: string, round: RingsRound): void {
    let kind = this.kinds.get(key);
    if (!kind) {
      const label = `${this.labelPrefix}${key}`;
      kind = {
        systems: new Set(),
        onZones: false,
        batch: new RingBatch(round.spec, label, this.drawn, this.hover),
        zones: new ZoneMarks(round.spec, `${label}.zones`, this.drawn),
      };
      kind.batch.setScale(this.scale);
      kind.zones.setCamScale(this.camScale);
      this.kinds.set(key, kind);
      this.parent.addChild(kind.batch.container, kind.zones.graphics, kind.zones.dragged);
    }
    kind.systems = new Set(round.systems);
    kind.onZones = round.onZones ?? false;
    this.place(kind);
  }

  /** Rings exactly the kinds `wanted` names. */
  sync(wanted: ReadonlyMap<string, RingsRound>): void {
    for (const [key, { batch, zones }] of this.kinds) {
      if (wanted.has(key)) continue;
      batch.destroy();
      zones.destroy();
      this.kinds.delete(key);
    }
    for (const [key, round] of wanted) this.set(key, round);
  }

  destroy(): void {
    this.sync(new Map());
  }

  private place({ systems, onZones, batch, zones }: Kind): void {
    const rings: RingAt[] = [];
    const onZone: RingAt[] = [];
    for (const id of systems) {
      const s = this.systems.get(id);
      if (!s) continue;
      const at = this.drawn.at(s);
      if (onZones && s.fe_zone) onZone.push({ id, ...feZoneCentre(at, s.fe_zone) });
      else rings.push({ id, x: at.x, y: at.y });
    }
    batch.place(rings);
    zones.place(onZone);
  }
}
