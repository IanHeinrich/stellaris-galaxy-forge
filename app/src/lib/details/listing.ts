import type { SystemDetails } from "../../generated/SystemDetails";

/** The lists of a system's details whose entries stand in that system alone. */
type Listed = "planets" | "megastructures" | "fleets_present";

/**
 * The entry `id` of `list` and the system it stands in, from whichever read details list it; null
 * where none read so far does.
 */
export function listing<L extends Listed>(
  details: ReadonlyMap<number, Pick<SystemDetails, L>>,
  list: L,
  id: number,
): { system: number; entry: SystemDetails[L][number] } | null {
  for (const [system, read] of details) {
    const entries: readonly SystemDetails[L][number][] = read[list];
    const entry = entries.find((e) => e.id === id);
    if (entry !== undefined) return { system, entry };
  }
  return null;
}
