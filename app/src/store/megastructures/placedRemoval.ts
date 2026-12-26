/**
 * Taking out what a scenario system's own block places, a ruin or an ambient object, once the
 * user confirms. Ids are places in the block, so the pages of the row and of every later one of
 * its kind close, and nothing is asked once another row has the place of the one shown.
 */
import * as ipc from "../../api/ipc";
import type { Op } from "../../generated/Op";
import type { SystemDetails } from "../../generated/SystemDetails";
import { t } from "../../lib/i18n/index";
import { removeAmbientObjectOp } from "../../lib/megastructures/ambientObjects";
import { placedFrom, removePlacedQuestion } from "../../lib/megastructures/megastructureRemoval";
import { keepsPlace, placedObjectRows, type PlacedRow } from "../../lib/megastructures/placedRows";
import { confirmDeletion, onlyWay } from "../confirmDeletion";
import { useDetailsStore } from "../detailsStore";
import { applyOp } from "../editor/editorEdits";
import { useGalaxyStore } from "../galaxyStore";
import type { GonePages } from "../inspectorStore";
import { documentMark } from "../questionStore";

/** What a removal of a placed row reads and sends. */
export interface PlacedRemoval {
  id: number;
  name: string;
  /** Its system, or null where no system read lists it. */
  system: number | null;
  /** The rows of its kind the system's own block places, from its details. */
  rows(details: SystemDetails): readonly PlacedRow[];
  /** What the button that takes it out reads. */
  action: string;
  op: Op;
  /** The pages that go, by the ids taken or renumbered. */
  gone(ids: number[]): GonePages;
}

export function removePlaced(removal: PlacedRemoval): Promise<boolean> {
  const { id, name, system } = removal;
  const shown = heldRows(removal);
  const pressedAt = documentMark();
  const outdated = system !== null && useDetailsStore.getState().stale.has(system);
  return confirmDeletion({
    name,
    async read() {
      if (!outdated && pressedAt === documentMark()) return placedFrom(shown, id);
      if (system === null) return null;
      const details = (await ipc.getSystemDetails([system])).find((d) => d.id === system);
      const rows = details === undefined ? [] : removal.rows(details);
      return keepsPlace(shown, rows, id) ? placedFrom(rows, id) : null;
    },
    question(ids) {
      if (ids === null) return null;
      const where = system === null ? null : useGalaxyStore.getState().systemName(system);
      return removePlacedQuestion(name, where);
    },
    answers: onlyWay(removal.action),
    apply: () => applyOp(removal.op),
    gone: (ids) => removal.gone(ids ?? []),
  });
}

/** The rows of the removal's kind that are shown now; none where its system isn't known. */
function heldRows({ system, rows }: PlacedRemoval): readonly PlacedRow[] {
  const details = system === null ? undefined : useDetailsStore.getState().details.get(system);
  return details === undefined ? [] : rows(details);
}

/** Takes ambient object `id`, named `name`, out of scenario system `system` once the user confirms. */
export function removeAmbientObject(
  id: number,
  name: string,
  system: number | null,
): Promise<boolean> {
  return removePlaced({
    id,
    name,
    system,
    rows: placedObjectRows,
    action: t("edits.ambient.delete"),
    op: removeAmbientObjectOp(id),
    gone: (ambientObjects) => ({ ambientObjects }),
  });
}
