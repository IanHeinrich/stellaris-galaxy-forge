/**
 * The rows of a system's Megastructures, Ambient objects and Modifiers: the mark each carries for
 * where it comes from, the page a megastructure row opens, and what each section says with no rows.
 */
import type { CapabilityFlag } from "../capabilities";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { RowOrigin } from "../../generated/RowOrigin";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { MessageKey } from "../i18n";

/** What a row the page can't edit is marked as. */
export type OriginMark = "initializer" | "file";

export const ORIGIN_MARK_TEXT: Record<OriginMark, MessageKey> = {
  initializer: "details.placed.from_initializer",
  file: "details.placed.from_file",
};

/** Where a megastructure row comes from: what its scenario spawn says; none in a save. */
export function originOf(row: MegastructureSummary): RowOrigin | undefined {
  return row.spawn?.origin;
}

/** The id the ops address a row from `origin` by, where the editor edits it as it stands. */
export function editableId(origin: RowOrigin | undefined): number | null {
  return origin?.from === "effect" && origin.editable ? origin.id : null;
}

/**
 * The mark of a row from `origin`, which the open document edits when `editable`: none for a
 * save's row, which has one source, or for one the document edits, which opens its page instead.
 */
export function originMark(origin: RowOrigin | undefined, editable: boolean): OriginMark | null {
  if (origin === undefined) return null;
  if (origin.from === "initializer") return "initializer";
  return effectMark(origin.editable, editable);
}

/**
 * The mark of a row of the scenario's own block, which the editor edits as it stands when
 * `adopted` and the open document edits when `editable`: none where both do.
 */
export function effectMark(adopted: boolean, editable: boolean): OriginMark | null {
  return adopted && editable ? null : "file";
}

/**
 * What the open document must support for a megastructure row from `origin` to open its page:
 * a save's needs its details, a scenario's own row the placing of structures; null for a row
 * whose page would show nothing to edit.
 */
export function megastructurePageNeeds(origin: RowOrigin | undefined): CapabilityFlag | null {
  if (origin === undefined) return "details";
  return editableId(origin) !== null ? "place_structures" : null;
}

/** What the Megastructures section says where the document can add one and the system has none. */
export const NO_MEGASTRUCTURES: MessageKey = "details.placed.no_megastructures";

/** What the Ambient objects section says where the document can add one and the system has none. */
export const NO_AMBIENT_OBJECTS: MessageKey = "details.placed.no_ambient_objects";

/** What the Modifiers section of a scenario system with none says. */
export const NO_SYSTEM_MODIFIERS: MessageKey = "details.placed.no_system_modifiers";

/** Where an ambient object stands when the game picks the spot. */
export const AT_A_RANDOM_SPOT: MessageKey = "details.placed.at_a_random_spot";

/** A row of a scenario system's own block: the id the ops address it by, and what and where it is. */
export interface PlacedRow {
  id: number;
  kind: string;
  what: string;
}

/** The ruins of a scenario system's own block, from its details. */
export function placedRuinRows(details: SystemDetails): PlacedRow[] {
  return details.megastructures.flatMap((row) => {
    const origin = originOf(row);
    return origin?.from === "effect"
      ? [{ id: origin.id, kind: row.kind, what: `${row.kind}|${row.at}` }]
      : [];
  });
}

/** The ambient objects of a scenario system's own block, from its details. */
export function placedObjectRows(details: SystemDetails): PlacedRow[] {
  return (details.spawn?.ambient_objects ?? []).flatMap((o) =>
    o.origin.from === "effect"
      ? [{ id: o.origin.id, kind: o.kind, what: `${o.kind}|${JSON.stringify(o.place)}` }]
      : [],
  );
}

/**
 * The ids of `before` an edit gave to another row or took away, where it changed how many rows
 * there are: an id is a place in the block, so adding or taking out a row, undo and redo included,
 * moves the rows after it. Where the count stayed, as after a move, no id changed hands.
 */
export function renumberedPlaced(
  before: readonly PlacedRow[],
  after: readonly PlacedRow[],
): number[] {
  if (before.length === after.length) return [];
  const now = new Map(after.map((row) => [row.id, row.what]));
  return before.filter((row) => now.get(row.id) !== row.what).map((row) => row.id);
}

/**
 * Whether `id` still names in `after` the row it named in `before`. One of the same kind that stands
 * somewhere else is that row moved, as long as no row was added or taken out and none stands where
 * it stood.
 */
export function keepsPlace(
  before: readonly PlacedRow[],
  after: readonly PlacedRow[],
  id: number,
): boolean {
  const was = before.find((row) => row.id === id);
  const is = after.find((row) => row.id === id);
  if (was === undefined || is === undefined) return false;
  if (was.what === is.what) return true;
  const elsewhere = after.some((row) => row.what === was.what);
  return before.length === after.length && was.kind === is.kind && !elsewhere;
}
