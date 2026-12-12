import type { PrecursorView } from "../generated/PrecursorView";
import type { SystemNode } from "../generated/SystemNode";

/** The `hiddenPrecursors` key that hides a system with no precursor flag. */
export const NO_PRECURSOR = "";

/** One precursor the legend lists: an install definition with how many systems carry its flag. */
export interface PrecursorRegion {
  key: string;
  name: string;
  /** Definition order, for `paletteColor` beyond the fixed list. */
  index: number;
  count: number;
}

/** Every system's precursor flags, resolved against the install's definitions. */
export interface PrecursorRegions {
  /** Precursors with at least one system, in definition order. */
  legend: readonly PrecursorRegion[];
  /** A system's precursor flag keys, in definition order; a system with none is absent. */
  bySystem: ReadonlyMap<number, readonly string[]>;
  /** Systems with no precursor flag. */
  none: number;
}

export const NO_PRECURSORS: PrecursorRegions = Object.freeze({
  legend: [],
  bySystem: new Map<number, readonly string[]>(),
  none: 0,
});

/** Each precursor's place in `defs`, by its region flag. A flag no definition names is no region. */
export function regionIndex(defs: readonly PrecursorView[]): ReadonlyMap<string, number> {
  return new Map(defs.map((def, index) => [def.key, index]));
}

/** A precursor a system can be marked for: its region flag, its name and its place in `defs`. */
export interface PrecursorChoice {
  key: string;
  name: string;
  index: number;
}

/**
 * The precursors of `defs` with a region among `systems`, in definition order. Read from the
 * galaxy as it was opened, it stays the same however the regions are edited, so a precursor whose
 * last system loses its flag can still be put back.
 */
export function precursorChoices(
  systems: Iterable<SystemNode>,
  defs: readonly PrecursorView[],
): PrecursorChoice[] {
  const index = regionIndex(defs);
  const found = new Set<string>();
  for (const system of systems) {
    for (const flag of system.flags) if (index.has(flag.name)) found.add(flag.name);
  }
  return defs
    .map((def, i) => ({ key: def.key, name: def.name, index: i }))
    .filter((choice) => found.has(choice.key));
}

/**
 * Each system's precursor flags, matched against the install's definitions and kept in
 * definition order. A flag no definition names, such as `precursor_system`, is not a region and
 * is ignored.
 */
export function composePrecursors(
  systems: ReadonlyMap<number, SystemNode>,
  defs: readonly PrecursorView[],
): PrecursorRegions {
  if (defs.length === 0) return NO_PRECURSORS;
  const indexOf = regionIndex(defs);
  const bySystem = new Map<number, readonly string[]>();
  const counts = new Map<string, number>();
  let none = 0;
  for (const system of systems.values()) {
    const keys = system.flags
      .map((flag) => flag.name)
      .filter((flag) => indexOf.has(flag))
      .sort((a, b) => indexOf.get(a)! - indexOf.get(b)!);
    if (keys.length === 0) {
      none++;
      continue;
    }
    bySystem.set(system.id, keys);
    for (const key of keys) counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const legend = defs
    .map((def, index) => ({ key: def.key, name: def.name, index, count: counts.get(def.key) ?? 0 }))
    .filter((region) => region.count > 0);
  return { legend, bySystem, none };
}
