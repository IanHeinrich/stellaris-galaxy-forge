import { requestTextures } from "../../lib/visual/textures";
import { shownBodyName } from "../../lib/details/labels";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import { queuedTextures } from "../layers/details/cell";
import type { Tip } from "../layers/details/Hover";
import { planetLines } from "../layers/details/planets";
import { BodyDrag } from "./bodyDrag";
import type { Exit, SystemContext } from "./context";
import { sameHandle, type Drag } from "./drag";
import { HandleDrag, handleTip } from "./handles";
import type { SceneTarget } from "./picking";
import { STRUCTURE_KINDS } from "./structures/kinds";
import { structureIn } from "./structures/structure";
import { wormholeDrag, wormholeTip } from "./wormholes";

/** What the pointer resting on `target` says; null for nothing. */
export function tipFor(ctx: SystemContext, target: SceneTarget | null): Tip | null {
  if (target === null) return null;
  switch (target.kind) {
    case "body":
      return bodyTip(ctx, target.id);
    case "wormhole": {
      const hole = ctx.wormholes.find((w) => w.id === target.id);
      return hole ? wormholeTip(hole) : null;
    }
    case "handle": {
      const held = ctx.handles.find((h) => sameHandle(h.ref, target.ref));
      return held ? handleTip(held) : null;
    }
    case "exit": {
      const lane = ctx.exits.find((e) => e.neighbour === target.id);
      return lane ? exitTip(lane) : null;
    }
    case "megastructure":
    case "starbase":
    case "ambient_object":
    case "fleet":
    case "fleet_group": {
      const shown = structureIn(ctx, target.kind, target.id);
      return shown ? STRUCTURE_KINDS[target.kind].tip(shown, ctx) : null;
    }
  }
}

/** A body's tooltip: its name and what the galaxy map says of a planet, asking for the art it shows. */
function bodyTip(ctx: SystemContext, id: number): Tip | null {
  const planet = ctx.bodyById.get(id)?.planet;
  if (!planet) return null;
  const queued = new Set<string>();
  const lines = planetLines(ctx, queuedTextures(queued), [planet]);
  if (queued.size > 0) requestTextures(queued);
  return { title: shownBodyName(planet, ctx.givenNames, ctx.names), lines };
}

function exitTip({ name, length }: Exit): Tip {
  return { title: name, lines: [{ label: t("map.system.lane_length"), value: String(length) }] };
}

/** Whether a left drag from `target` moves it: a body, a wormhole or a structure that can move, or a handle. */
export function movable(ctx: SystemContext, target: SceneTarget | null): boolean {
  if (target === null) return false;
  switch (target.kind) {
    case "body": {
      const own = ctx.editing.bodies.get(target.id);
      return own?.move === true || own?.detachOnly === true;
    }
    case "wormhole":
      return ctx.wormholes.some((hole) => hole.id === target.id && hole.movable);
    case "handle":
      return true;
    case "megastructure":
    case "starbase":
    case "ambient_object":
    case "fleet":
    case "fleet_group": {
      if (STRUCTURE_KINDS[target.kind].drag === null) return false;
      const move = structureIn(ctx, target.kind, target.id)?.move;
      return move != null && move.place !== "fixed";
    }
    case "exit":
      return false;
  }
}

/** The drag of what `target` names, pressed at `from`, or null where it may not move. */
export function dragOf(target: SceneTarget, frame: SystemContext, from: Pt): Drag | null {
  switch (target.kind) {
    case "body":
      return BodyDrag.start(frame, target.id, from);
    case "wormhole":
      return wormholeDrag(frame, target.id, from);
    case "handle":
      return HandleDrag.start(frame, target.ref, from);
    case "megastructure":
    case "starbase":
    case "ambient_object":
    case "fleet":
    case "fleet_group":
      return STRUCTURE_KINDS[target.kind].drag?.(frame, target.id, from) ?? null;
    case "exit":
      return null;
  }
}
