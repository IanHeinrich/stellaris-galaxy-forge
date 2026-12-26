import type { Op } from "../../../generated/Op";
import { DEFAULT_LANDSCAPE } from "../../../lib/details/planetLandscape";
import { DEFAULT_MODEL } from "../../../lib/details/planetModel";
import { msg } from "../../../lib/i18n";
import { oneStep } from "../../../lib/systemsBatch";
import { SAVE_BODY_OPS } from "../../../store/bodies/planetEditAdapter.save";
import type { PlanetLook } from "./look";

/**
 * The one edit that gives body `body`, called `name`, the look `next` in place of `current`; null
 * where they are the same.
 */
export function lookEdit(
  body: number,
  name: string,
  current: PlanetLook,
  next: PlanetLook,
): Op | null {
  const ops = [
    SAVE_BODY_OPS.setModel(body, next.model ?? DEFAULT_MODEL, current.model),
    SAVE_BODY_OPS.setLandscape(body, next.landscape ?? DEFAULT_LANDSCAPE, current.landscape),
    next.ring === current.ring ? null : SAVE_BODY_OPS.setRing(body, next.ring),
  ].filter((op) => op !== null);
  return ops.length === 0 ? null : oneStep(ops, msg("ops.changed_look", { body: name }));
}
