/**
 * Where a megastructure can go when the window that adds it was opened for a whole system: the
 * spots it was read for, each with what goes there, and the one the stage picked is added at.
 */
import type { MegastructureView } from "../../generated/MegastructureView";
import { t, type MessageKey } from "../i18n";
import { fitOf, type MegastructureFits } from "./megastructureFits";
import { isRuin } from "./megastructureLabels";
import type { MegastructureEntry, MegastructureSpot } from "./megastructurePicks";
import { entryStages } from "./megastructureStagePick";

/** A spot of a system and what goes there. */
export interface SpotFits {
  readonly spot: MegastructureSpot;
  readonly fits: MegastructureFits;
}

/** What tells `spot` apart from the system's others: its body, or that it is empty space. */
export function spotKey(spot: MegastructureSpot): string {
  return spot.kind === "body" ? `body:${spot.body}` : "space";
}

/** The spots that take a type, `kind` as they offer it: those that would refuse it only when all would. */
export function spotsTaking(places: readonly SpotFits[], kind: string): readonly SpotFits[] {
  const offering = places.filter(({ fits }) => fits.has(kind));
  const taking = offering.filter(({ fits }) => fits.get(kind)?.refusal === null);
  return taking.length > 0 ? taking : offering;
}

/** The spot `kind` is added at: the one of key `chosen` where that takes it, else the first that does. */
export function spotTaking(
  places: readonly SpotFits[],
  kind: string,
  chosen: string | null,
): SpotFits | undefined {
  const taking = spotsTaking(places, kind);
  return taking.find(({ spot }) => spotKey(spot) === chosen) ?? taking[0];
}

/** Every type that goes at one of `places`, each with its fit at the spot it is added at. */
export function offeredAt(places: readonly SpotFits[], chosen: string | null): MegastructureFits {
  if (places.length === 1) return places[0].fits;
  const offered = new Map<string, NonNullable<ReturnType<typeof fitOf>>>();
  for (const { fits } of places) {
    for (const kind of fits.keys()) {
      if (offered.has(kind)) continue;
      const fit = spotTaking(places, kind, chosen)?.fits.get(kind);
      if (fit !== undefined) offered.set(kind, fit);
    }
  }
  return offered;
}

/** A kind of spot, as the window groups its list by it. */
type SpotKind = "star" | "planet" | "space";

const GROUPS: Readonly<Record<SpotKind, MessageKey>> = {
  star: "megastructures.group_star",
  planet: "megastructures.group_planet",
  space: "megastructures.in_space",
};
const RUINS: MessageKey = "megastructures.group_ruins";

/** The window's groups, in the order it lists them. */
export function placeGroups(): string[] {
  return [GROUPS.star, GROUPS.planet, GROUPS.space, RUINS].map((key) => t(key));
}

function spotKinds(entry: MegastructureEntry, places: readonly SpotFits[]): ReadonlySet<SpotKind> {
  const kinds = entryStages(entry).flatMap(({ key }) =>
    spotsTaking(places, key).map(({ spot }): SpotKind => {
      if (spot.kind === "space") return "space";
      return spot.star ? "star" : "planet";
    }),
  );
  return new Set(kinds);
}

/** What the list says at the end of `entry`'s row: where it goes. */
export function placeWords(entry: MegastructureEntry, places: readonly SpotFits[]): string {
  const kinds = spotKinds(entry, places);
  if (kinds.has("star") && kinds.has("planet")) return t("megastructures.around_either");
  const [kind] = kinds;
  return kind === undefined ? "" : t(GROUPS[kind]);
}

/** Whether `entry` is a ruin or has one among its rows. */
function hasRuin(entry: MegastructureEntry, types: ReadonlyMap<string, MegastructureView>) {
  return entry.chains.some((chain) => {
    const type = types.get(chain.finished);
    return chain.kind === "ruins" || (type !== undefined && isRuin(type));
  });
}

/** The groups `entry` stands in: each kind of spot it goes at, and Ruins where `ruins` is a group. */
export function entryGroups(
  entry: MegastructureEntry,
  places: readonly SpotFits[],
  types: ReadonlyMap<string, MegastructureView>,
  ruins: boolean,
): string[] {
  const groups = [...spotKinds(entry, places)].map((kind) => t(GROUPS[kind]));
  return ruins && hasRuin(entry, types) ? [...groups, t(RUINS)] : groups;
}

/** Whether Ruins tells some of `entries` from the others, which it doesn't where all are ruins. */
export function ruinsApart(
  entries: readonly MegastructureEntry[],
  types: ReadonlyMap<string, MegastructureView>,
): boolean {
  return entries.some((entry) => !hasRuin(entry, types));
}
