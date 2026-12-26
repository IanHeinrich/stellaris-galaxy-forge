import { Container } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import { WATCH_COLOURS, type WatchRings } from "../../lib/watchlist";
import type { Camera } from "../Camera";
import type { RenderContext } from "../RenderContext";
import type { DrawnChange, DrawnPositions } from "../drawnPositions";
import type { RingSpec } from "./highlights/RingBatch";
import type { MapLayer } from "./MapLayer";
import { SystemRings } from "./SystemRings";
import { RING_RADIUS, WATCH_RING_STEP } from "../../lib/visual/style";

const WATCH_RING = { width: 2, alpha: 0.85 };

function specOf(rings: WatchRings): RingSpec {
  // Past the last colour the rings repeat with the colours, so an entry's ring can hide another's.
  const step = rings.slot % WATCH_COLOURS.length;
  return {
    color: rings.colour,
    radius: RING_RADIUS.watchlist + WATCH_RING_STEP * step,
    width: WATCH_RING.width,
    alpha: WATCH_RING.alpha,
  };
}

/** One batch per entry: two entries share a colour once every colour is taken. */
function batchKey(rings: WatchRings): string {
  return `${rings.slot}:${rings.colour}`;
}

/** A ring in its entry's colour around every system a shown watchlist entry finds. */
export class WatchlistLayer implements MapLayer {
  readonly id = "watchlist" as const;
  readonly container = new Container();
  private readonly rings: SystemRings;

  constructor(drawn: DrawnPositions) {
    this.rings = new SystemRings(this.container, "watch.", drawn);
  }

  rebuild(ctx: RenderContext): void {
    this.rings.rebuild(ctx);
  }

  applyDelta(d: GalaxyDelta): void {
    this.rings.applyDelta(d);
  }

  setWatchlist(rings: readonly WatchRings[]): void {
    this.rings.sync(
      new Map(
        rings.map((entry) => [batchKey(entry), { spec: specOf(entry), systems: entry.systems }]),
      ),
    );
  }

  onViewport(cam: Camera): void {
    this.rings.onViewport(cam);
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
}
