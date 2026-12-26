import { Container } from "pixi.js";
import { NO_PRECURSOR } from "../../lib/empires/precursors";
import { DETAIL_SCALE } from "../../lib/visual/labels";
import { NO_PRECURSOR_COLOR, precursorColor } from "../../lib/visual/precursorColors";
import { RING_RADIUS } from "../../lib/visual/style";
import type { Camera } from "../Camera";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import type { DrawnChange, DrawnPositions } from "../drawnPositions";
import type { RingSpec } from "./highlights/RingBatch";
import type { MapLayer } from "./MapLayer";
import { SystemRings } from "./SystemRings";

const RING = { width: 2.5, alpha: 0.9 };
const NONE_RING: RingSpec = {
  color: NO_PRECURSOR_COLOR,
  radius: RING_RADIUS.precursor,
  width: 1,
  alpha: 0.6,
};

/** Where the first arc of a split ring starts: the top of the ring. */
const SPLIT_START = -Math.PI / 2;
/** The angle left clear between two arcs of a split ring, so neighbouring colours stay apart. */
const SPLIT_GAP = 0.14;
/** The rings fade in between these zooms, so close up they say which systems are members. */
const RINGS_FROM_SCALE = DETAIL_SCALE / 2;
const RINGS_FULL_SCALE = DETAIL_SCALE;

/** The `slot`-th of `of` equal arcs, or the whole ring for a system in one region. */
function arcOf(slot: number, of: number): RingSpec["arc"] {
  if (of < 2) return undefined;
  const span = (2 * Math.PI) / of;
  const start = SPLIT_START + slot * span + SPLIT_GAP / 2;
  return { start, end: start + span - SPLIT_GAP };
}

function specOf(color: number, slot: number, of: number): RingSpec {
  return { color, radius: RING_RADIUS.precursor, ...RING, arc: arcOf(slot, of) };
}

/** How much of the rings shows at `scale`: none zoomed out, all close up. */
function ringShare(scale: number): number {
  const t = (scale - RINGS_FROM_SCALE) / (RINGS_FULL_SCALE - RINGS_FROM_SCALE);
  return Math.min(1, Math.max(0, t));
}

/**
 * Close up, a ring in its precursor's colour round every system in a precursor region, split into
 * one arc per shown precursor where regions overlap, and a thin grey ring round the systems in
 * none. Its switch sits under the Precursors layer in the Layers menu, off until the player turns
 * it on, and it draws only while that layer is on too.
 */
export class PrecursorRingsLayer implements MapLayer {
  readonly id = "precursorRings" as const;
  readonly container = new Container({ label: "rings" });
  private readonly rings: SystemRings;
  private ctx: RenderContext = EMPTY_CONTEXT;

  constructor(drawn: DrawnPositions) {
    this.rings = new SystemRings(this.container, "precursor.", drawn);
  }

  rebuild(ctx: RenderContext): void {
    const previous = this.ctx;
    this.ctx = ctx;
    this.rings.rebuild(ctx);
    if (
      ctx.galaxy !== previous.galaxy ||
      ctx.systems !== previous.systems ||
      ctx.precursors !== previous.precursors ||
      ctx.hiddenPrecursors !== previous.hiddenPrecursors
    ) {
      this.rings.sync(this.wanted());
    }
  }

  applyDelta(): void {
    // A delta comes with a fresh context, and `rebuild` reads the systems from that.
  }

  onViewport(cam: Camera): void {
    this.rings.onViewport(cam);
    this.container.alpha = ringShare(cam.scale);
    this.container.renderable = this.container.alpha > 0;
  }

  onDrawn(change: DrawnChange): void {
    this.rings.onDrawn(change);
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.rings.destroy();
    this.container.destroy({ children: true });
  }

  /** The systems each kind of ring goes round. */
  private wanted(): Map<string, { spec: RingSpec; systems: number[] }> {
    const { precursors, hiddenPrecursors: hidden, systems } = this.ctx;
    const wanted = new Map<string, { spec: RingSpec; systems: number[] }>();
    if (precursors.legend.length === 0 && precursors.none === 0) return wanted;
    const colors = new Map(precursors.legend.map((region) => [region.key, region.index]));
    const add = (key: string, spec: () => RingSpec, system: number) => {
      let entry = wanted.get(key);
      if (!entry) {
        entry = { spec: spec(), systems: [] };
        wanted.set(key, entry);
      }
      entry.systems.push(system);
    };
    for (const system of systems.values()) {
      const keys = precursors.bySystem.get(system.id);
      if (!keys) {
        if (!hidden.has(NO_PRECURSOR)) add("none", () => NONE_RING, system.id);
        continue;
      }
      const shown = keys.filter((key) => !hidden.has(key));
      shown.forEach((key, slot) => {
        const color = precursorColor(colors.get(key) ?? 0);
        const batchKey = `${key}:${color}:${slot}/${shown.length}`;
        add(batchKey, () => specOf(color, slot, shown.length), system.id);
      });
    }
    return wanted;
  }
}
