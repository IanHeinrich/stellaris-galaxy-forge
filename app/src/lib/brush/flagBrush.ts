import type { SystemNode } from "../../generated/SystemNode";
import type { PrecursorChoice } from "../empires/precursors";
import { precursorColor } from "../visual/precursorColors";
import { ACCENT_COLOR, REFUSED_COLOR } from "../visual/style";

/** What a flag stroke does: the system flag it paints, and whether Alt takes it off instead. */
export interface FlagBrush {
  /** The flag; null where none is chosen and the save has no precursor region to default to. */
  name: string | null;
  remove: boolean;
}

/** The flag the brush paints: the one chosen, else the first precursor region of the opened save. */
export function chosenFlag(
  chosen: string | null,
  precursors: readonly PrecursorChoice[],
): string | null {
  return chosen ?? precursors[0]?.key ?? null;
}

/** Whether `system` holds flag `name`. */
export function holdsFlag(system: SystemNode, name: string): boolean {
  return system.flags.some((flag) => flag.name === name);
}

/**
 * The systems of `ids` a stroke changes: those lacking the flag, or holding it when the stroke
 * removes it. A system `systems` no longer holds is dropped.
 */
export function flagChanges(
  ids: Iterable<number>,
  systems: ReadonlyMap<number, SystemNode>,
  name: string,
  remove: boolean,
): number[] {
  return [...ids].filter((id) => {
    const system = systems.get(id);
    return system !== undefined && holdsFlag(system, name) === remove;
  });
}

/**
 * The colour a flag stroke rings its systems in: the refusal red when it removes, the precursor's
 * colour for a region flag, else the accent. `regions` is each region flag's place in the install's
 * precursor definitions.
 */
export function flagColor(brush: FlagBrush, regions: ReadonlyMap<string, number>): number {
  if (brush.remove) return REFUSED_COLOR;
  const region = brush.name === null ? undefined : regions.get(brush.name);
  return region === undefined ? ACCENT_COLOR : precursorColor(region);
}
