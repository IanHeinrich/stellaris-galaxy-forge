import type { MegastructureRow } from "../../generated/MegastructureRow";
import type { MegastructureRowKind as RowKind } from "../../generated/MegastructureRowKind";
import type { MegastructureView } from "../../generated/MegastructureView";

/** Whether a type is a ruined, restored, destroyed or derelict variant of a working one. */
export function isVariant(type: MegastructureView): boolean {
  return type.variant_of !== null;
}

/** Whether the game data says the dialog leaves a type out, whatever the save. */
const offerHidden = (type: MegastructureView) => type.offer.offer === "hidden";

/** What a row of a megastructure holds: as the game data says, or a ring world's site and whole ring. */
export type MegastructureRowKind = RowKind | "ring";

/** A key's words with stage numbers left out: `ehof_megastructure_phase0` → ehof megastructure phase. */
export function stemWords(key: string): string[] {
  return key
    .split("_")
    .map((word) => word.replace(/\d+$/, ""))
    .filter((word) => word !== "");
}

export const stem = (key: string) => stemWords(key).join("_");

export interface Row {
  kind: MegastructureRowKind;
  keys: string[];
  label: string | null;
  /** Whether its label names a star class its keys spell. */
  starClass?: boolean;
  /** For a ruins row, the label of the variant row whose star class or kind it shares. */
  attached: string | null;
  /** For a ruins row, what tells it apart from the others of its kind. */
  part?: string;
}

/** Whether a row holds only types the game makes from script and no localisation names. */
export function isInternal(
  row: Row,
  types: ReadonlyMap<string, MegastructureView>,
  named: (key: string) => boolean,
): boolean {
  return row.keys.every((key) => types.get(key)!.script_only && !named(key));
}

/**
 * The rows of each megastructure of `types`, as the game data places its types, stages in order.
 * Where `types` holds none of a main build chain, the first working row stands as it.
 */
export function familyRows(types: Iterable<MegastructureView>): Row[][] {
  const families = new Map<string, { at: MegastructureRow; key: string }[]>();
  for (const { key, row: at } of types) {
    if (at === null) continue;
    const family = families.get(at.family);
    if (family) family.push({ at, key });
    else families.set(at.family, [{ at, key }]);
  }
  return [...families.values()].map((family) => {
    family.sort((a, b) => a.at.row - b.at.row || a.at.stage - b.at.stage);
    const rows = new Map<number, Row>();
    for (const { at, key } of family) {
      const row = rows.get(at.row);
      if (row) row.keys.push(key);
      else rows.set(at.row, { kind: at.kind, keys: [key], label: null, attached: null });
    }
    const [first, ...others] = rows.values();
    return first.kind === "variant" ? [{ ...first, kind: "build" }, ...others] : [first, ...others];
  });
}

/**
 * The rows of one megastructure the dialog shows: none when the game data offers no stage of its
 * first, else each row without its hidden stages, and without a row left empty.
 */
export function shownRows(
  rows: readonly Row[],
  types: ReadonlyMap<string, MegastructureView>,
): Row[] | null {
  const hidden = (key: string) => offerHidden(types.get(key)!);
  if (rows[0].keys.every(hidden)) return null;
  return rows
    .map((row) => ({ ...row, keys: row.keys.filter((key) => !hidden(key)) }))
    .filter((row) => row.keys.length > 0);
}
