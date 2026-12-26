import { Container } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { Outcome } from "../../lib/scenario/prepareCopy";
import { OUTCOME_COLORS, OUTCOME_STROKE } from "../../lib/visual/outcomeColors";
import { RING_RADIUS } from "../../lib/visual/style";
import type { Camera } from "../Camera";
import type { RenderContext } from "../RenderContext";
import type { DrawnChange, DrawnPositions } from "../drawnPositions";
import type { RingSpec } from "./highlights/RingBatch";
import type { MapLayer } from "./MapLayer";
import { type RingsRound, SystemRings } from "./SystemRings";

function specOf(outcome: Outcome): RingSpec {
  return {
    color: OUTCOME_COLORS[outcome],
    radius: RING_RADIUS.outcome,
    ...OUTCOME_STROKE,
  };
}

/**
 * A ring round every new starting position and new fallen empire zone the Prepare choices draw,
 * each in its own colour: a zone's round its own ring, not its anchor. Nothing else is marked.
 */
export class OutcomesLayer implements MapLayer {
  readonly id = "outcomes" as const;
  readonly container = new Container();
  private readonly rings: SystemRings;

  constructor(drawn: DrawnPositions) {
    this.rings = new SystemRings(this.container, "outcome.", drawn);
  }

  rebuild(ctx: RenderContext): void {
    this.rings.rebuild(ctx);
  }

  applyDelta(d: GalaxyDelta): void {
    this.rings.applyDelta(d);
  }

  setOutcome(outcomes: ReadonlyMap<number, Outcome>): void {
    const ringed = [...outcomes];
    const roundsOf = (outcome: Outcome): RingsRound => ({
      spec: specOf(outcome),
      systems: ringed.filter(([, own]) => own === outcome).map(([id]) => id),
      onZones: outcome === "zone",
    });
    this.rings.sync(new Map([...new Set(outcomes.values())].map((o) => [o, roundsOf(o)])));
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
