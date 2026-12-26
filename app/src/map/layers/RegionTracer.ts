import type { BorderDefines } from "../../generated/BorderDefines";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SystemNode } from "../../generated/SystemNode";
import type { Reply } from "../../lib/geometry/territories";
import { territoryParams, type TerritorySystem } from "../../lib/geometry/territory";
import type { TerritoryClient } from "../../lib/geometry/territoryClient";
import type { RenderContext } from "../RenderContext";

/** The traced region of each group that has one, by the group's key. */
export type Traced = Extract<Reply, { kind: "regions" }>["outlines"];

/** Whether a system stands where it stood, on the same lanes. */
function sameGround(a: TerritorySystem, b: SystemNode): boolean {
  if (a.x !== b.x || a.y !== b.y || a.lanes.length !== b.lanes.length) return false;
  return a.lanes.every((lane, i) => lane.to === b.lanes[i].to);
}

/**
 * Traces groups of systems into regions as if each were one empire's and every other system
 * unowned, and knows once a change to the galaxy leaves them out of date. Only the answer to the
 * latest request is handed on. The client is made with the first request, because a worker costs
 * memory in the many galaxies that never need one.
 */
export class RegionTracer {
  private client: TerritoryClient | null = null;
  /** Where the systems stood, and on which lanes, when they were last traced. */
  private ground = new Map<number, TerritorySystem>();
  private border: BorderDefines | null = null;
  private moved = false;
  /** Bumped with every request, so an answer that was overtaken is told apart and dropped. */
  private epoch = 0;

  constructor(
    private readonly connect: () => TerritoryClient,
    private readonly onTraced: (regions: Traced) => void,
  ) {}

  trace(ctx: RenderContext, groups: [number, number[]][]): void {
    this.epoch++;
    this.moved = false;
    this.border = ctx.border;
    this.ground = new Map();
    for (const { id, x, y, lanes } of ctx.systems.values()) {
      this.ground.set(id, { id, x, y, owner: null, lanes });
    }
    if (!this.client) {
      this.client = this.connect();
      this.client.onReply((reply) => {
        if (reply.kind === "regions" && reply.epoch === this.epoch) this.onTraced(reply.outlines);
      });
    }
    this.client.regions(this.ground.values(), territoryParams(ctx.border), groups, this.epoch);
  }

  /** Takes in a delta; whether it moves, reconnects, adds or removes a system the regions stand on. */
  applyDelta(d: GalaxyDelta): boolean {
    const moved =
      (d.removed?.length ?? 0) > 0 ||
      d.systems.some((s) => {
        const was = this.ground.get(s.id);
        return !was || !sameGround(was, s);
      });
    if (moved) this.moved = true;
    return moved;
  }

  /** Whether the systems or the border defines are no longer the ones last traced. */
  isStale(ctx: RenderContext): boolean {
    return this.moved || ctx.border !== this.border;
  }

  /** Drops the answer still to come. */
  forget(): void {
    this.epoch++;
  }

  destroy(): void {
    this.forget();
    this.client?.destroy();
  }
}
