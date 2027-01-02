import type {
  MegastructureSpot,
  MegastructureStage,
  MegastructureChain,
  MegastructureEntry,
} from "./megastructurePicks";
import { searchText } from "../text";

/** Every stage of `entry`, row by row. */
export function entryStages(entry: MegastructureEntry): MegastructureStage[] {
  return entry.chains.flatMap((chain) => chain.stages);
}

/** Where stage `key` stands in `entries`: its megastructure, row and tile; null when none has it. */
export function findStage(
  entries: readonly MegastructureEntry[],
  key: string | null,
): { entry: MegastructureEntry; chain: MegastructureChain; stage: MegastructureStage } | null {
  for (const entry of entries) {
    for (const chain of entry.chains) {
      const stage = chain.stages.find((s) => s.key === key);
      if (stage) return { entry, chain, stage };
    }
  }
  return null;
}

/** The stage a megastructure opens on: its first row's finished stage. */
export function entryDefault(entry: MegastructureEntry): string {
  return entry.chains[0].finished;
}

/**
 * The megastructures whose name, or the name or key of one of whose stages, holds `query`,
 * ignoring case; every named one for a blank query. An unnamed one shows only when the key of
 * one of its stages holds the query.
 */
export function matchingEntries(
  entries: readonly MegastructureEntry[],
  query: string,
): MegastructureEntry[] {
  const needle = searchText(query.trim());
  const holds = (text: string) => searchText(text).includes(needle);
  return entries.filter((entry) => {
    if (entry.unnamed) return needle !== "" && entryStages(entry).some((s) => holds(s.key));
    return (
      needle === "" ||
      holds(entry.label) ||
      entryStages(entry).some((stage) => holds(stage.label) || holds(stage.key))
    );
  });
}

/** The base game type each kind of spot opens on when nothing was added before. */
const USUAL = { star: "dyson_sphere_5", planet: "think_tank_3", space: "hyper_relay" } as const;

/**
 * The stage the dialog opens on, passing over any the save would refuse here: `last`, the type
 * added last, when it goes here; else a Dyson Sphere on a star or with no `spot` yet, a Science Nexus on a planet or a
 * Hyper Relay in space, when the base game's section has it; else the first finished stage, base
 * game first; else the first stage at all. When every stage is refused, the first megastructure's
 * finished one.
 */
export function defaultStage(
  entries: readonly MegastructureEntry[],
  spot: MegastructureSpot | null,
  last: string | null,
): string | null {
  const usable = (list: readonly MegastructureEntry[], key: string | null) =>
    findStage(list, key)?.stage.refused === null;
  if (usable(entries, last)) return last;
  const listed = entries.filter((entry) => !entry.unnamed);
  const base = listed.filter((entry) => entry.section === null);
  const usual =
    spot === null
      ? USUAL.star
      : spot.kind === "space"
        ? USUAL.space
        : spot.star
          ? USUAL.star
          : USUAL.planet;
  if (usable(base, usual)) return usual;
  const finished = [...base, ...listed].map(entryDefault).find((key) => usable(entries, key));
  if (finished !== undefined) return finished;
  const any = listed.flatMap(entryStages).find((stage) => stage.refused === null);
  if (any !== undefined) return any.key;
  return entries.length === 0 ? null : entryDefault(entries[0]);
}

/**
 * The stage the dialog has selected among the megastructures `visible` through the filter: the
 * one `picked`, else the one it opens on, when visible; else the first visible megastructure's
 * opening stage. Null when the filter hides every megastructure, so Add and Enter act only on a
 * stage the player can see, and when `entries` no longer has the one picked, so a reload that
 * loses it picks no other.
 */
export function selectedStage(
  entries: readonly MegastructureEntry[],
  visible: readonly MegastructureEntry[],
  picked: string | null,
  spot: MegastructureSpot | null,
  last: string | null,
): { entry: MegastructureEntry; chain: MegastructureChain; stage: MegastructureStage } | null {
  if (picked !== null && findStage(entries, picked) === null) return null;
  return (
    findStage(visible, picked ?? defaultStage(entries, spot, last)) ??
    findStage(visible, defaultStage(visible, spot, null))
  );
}
