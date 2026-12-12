import { useState, type ReactNode } from "react";
import { hiddenContentLines } from "../../../lib/special";
import { useGameDataStore } from "../../../store/gameDataStore";
import { FilterField, FILTER_MIN } from "../../parts";

/** The lines a system's flags lead with: what galaxy generation hid there, one each. */
export function useHiddenContentLines(system: number): string[] {
  const kinds = useGameDataStore((s) => s.special.get(system)?.kinds);
  return hiddenContentLines(kinds ?? []);
}

/**
 * A list of flags past `FILTER_MIN`, narrowed by a filter field: the field, `null` for a shorter
 * list, and what it leaves, by the name `nameOf` reads.
 */
export function useFlagFilter<T>(
  flags: readonly T[],
  nameOf: (flag: T) => string,
): { field: ReactNode; listed: readonly T[] } {
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const listed =
    needle === "" ? flags : flags.filter((flag) => nameOf(flag).toLowerCase().includes(needle));
  const field =
    flags.length > FILTER_MIN ? (
      <FilterField label={`Filter ${flags.length} flags`} value={query} onChange={setQuery} />
    ) : null;
  return { field, listed };
}
