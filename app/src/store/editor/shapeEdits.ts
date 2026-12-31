/** Placing the pending shape: its systems and lanes, or the selection it arranges. */
import * as ipc from "../../api/ipc";
import type { EditResult } from "../../generated/EditResult";
import type { Op } from "../../generated/Op";
import type { SystemPick } from "../../generated/SystemPick";
import { shapePath } from "../../lib/placement/rules";
import { shapePlacement } from "../../lib/shapes/placement";
import { arrangeDescription, placeLead } from "../../lib/shapes/shapeCopy";
import type { PendingShape, ShapePreview } from "../../lib/shapes/types";
import { refused, runEdit, runOp } from "./editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { arrangeSystems, placeDescription, placeSystems, rolledArgs } from "./placeSystems";
import { placementNow, shapeGround, shapePreview, shapeRefusal } from "./shapePreview";
import { useToolStore } from "../toolStore";

/** How the open document takes a shape's systems. */
function pathNow() {
  return shapePath(useFileSessionStore.getState().capabilities);
}

/**
 * `pending`'s selection arranged again on the galaxy as it is now, each system where `shown` put
 * it, as one Batch; throws where the preview would refuse it.
 */
function arrangeOp(pending: PendingShape, shown: ShapePreview): Op | null {
  const arranged = placementNow(pending, shown.arranged?.moves)?.arranged;
  if (!arranged) return null;
  if (arranged.refusal !== null) throw new Error(arranged.refusal);
  return arrangeSystems(arranged, arrangeDescription(pending, arranged));
}

/** `pending` laid out again on the galaxy as it is now; null when it places nothing. */
function laidOut(pending: PendingShape): ShapePreview | null {
  const ground = shapeGround(pending);
  const placement = ground && shapePlacement(pending, ground);
  return placement && placement.points.length > 0 ? placement : null;
}

/**
 * Lays `pending` out again on the galaxy as it is when its turn comes, under the same seed, so an
 * edit queued ahead is built on, and sends it the way the document takes it.
 */
function sendShape(pending: PendingShape, shown: ShapePreview): Promise<EditResult | null> {
  if (pending.purpose.kind === "arrange") return runOp(() => arrangeOp(pending, shown));
  const lead = placeLead(pending);
  const path = pathNow();
  switch (path) {
    case null:
      return Promise.resolve(null);
    case "statements":
      return runOp(() => {
        const placement = laidOut(pending);
        return placement && placeSystems(placement, lead);
      });
    case "rolled":
      return runEdit(async () => {
        const placement = laidOut(pending);
        if (placement === null) return null;
        const refusal = shapeRefusal(placement, path);
        if (refusal !== null) throw new Error(refusal);
        const description = placeDescription(lead, placement.points, placement.pairs);
        const classes = placement.classes!;
        const pickOf = (i: number): SystemPick => ({ kind: "class", star_class: classes[i] });
        return ipc.addRandomSystems(rolledArgs(placement, pickOf, pending.seed, description));
      });
  }
}

/**
 * Places the pending shape's systems and lanes as one edit, built in the queue from the same
 * seed, and clears it. Resolves true when the edit applied.
 */
export async function placePendingShape(): Promise<boolean> {
  const pending = useToolStore.getState().pendingShape;
  const shown = shapePreview();
  if (pending === null || shown === null || shown.points.length === 0) return false;
  if (refused(shapeRefusal(shown, pathNow()))) return false;
  const sent = sendShape(pending, shown);
  useToolStore.setState({ pendingShape: null, placingShape: shown });
  let placed = false;
  try {
    placed = (await sent) !== null;
    if (placed && pending.purpose.kind === "arrange") useToolStore.getState().leaveArrange();
    return placed;
  } finally {
    const tools = useToolStore.getState();
    if (tools.placingShape === shown) useToolStore.setState({ placingShape: null });
    // A refused or failed edit gives the shape back, unless the player has drawn another.
    if (!placed && tools.tool === "shape" && tools.pendingShape === null) {
      useToolStore.setState({ pendingShape: pending });
    }
  }
}
