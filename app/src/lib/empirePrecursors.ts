import type { EmpirePrecursor } from "../generated/EmpirePrecursor";
import type { HeldPrecursor } from "../generated/HeldPrecursor";
import type { PrecursorOffer } from "../generated/PrecursorOffer";
import type { PrecursorRefusal } from "../generated/PrecursorRefusal";
import type { SystemNode } from "../generated/SystemNode";
import { jumpsFrom } from "./planetMove";
import type { PrecursorChoice } from "./precursors";

/** How many hyperlane jumps from an empire's systems a region system counts as near its space. */
export const NEAR_JUMPS = 5;

/** What the Precursor block's select shows when the empire has none. */
export const NO_PRECURSOR_LABEL = "None";

/** The select's line for each precursor the replay refuses, as a player reads it. */
const REFUSALS: Record<PrecursorRefusal, string> = {
  no_intro: "No event in your game starts this precursor, so Galaxy Forge can't give it.",
  many_intros:
    "Several events in your game start this precursor, so Galaxy Forge can't tell which to follow.",
  unwritable: "Galaxy Forge can't give this precursor yet.",
};

/** Why the block is a locked row once the empire's chain has gone on. */
export const PROGRESSED_REASON =
  "The precursor's chain has gone on since its first event, so it can't be changed.";

/** Why a precursor that came another way is shown read-only. */
export const OTHER_REASON =
  "This precursor came from the empire's origin or an event Galaxy Forge can't undo, so it can't be changed here.";

/** One line of the Precursor block's select: a precursor with a region here, or why it can't be chosen. */
export interface PrecursorOption {
  key: string;
  name: string;
  /** Its place in the install's definitions, for its map colour. */
  index: number;
  disabledReason?: string;
}

/**
 * The precursors the select lists: those with a region in the galaxy as it was opened, in
 * definition order, each disabled with its reason where the install's intro can't give it.
 */
export function precursorOptions(
  regions: readonly PrecursorChoice[],
  offers: readonly PrecursorOffer[],
): PrecursorOption[] {
  const byKey = new Map(offers.map((offer) => [offer.key, offer]));
  return regions.flatMap((region) => {
    const offer = byKey.get(region.key);
    if (offer === undefined) return [];
    const option: PrecursorOption = { key: region.key, name: region.name, index: region.index };
    if (offer.refused !== undefined) option.disabledReason = REFUSALS[offer.refused];
    return [option];
  });
}

/** The precursor key an empire holds, whichever way it came; null for none or not read. */
export function heldKey(held: HeldPrecursor): string | null {
  switch (held.kind) {
    case "given":
    case "progressed":
      return held.precursor;
    case "other":
      return held.precursor ?? null;
    case "none":
    case "unread":
      return null;
    default:
      return held satisfies never;
  }
}

/** The empire's precursor as a line names it: its name, "None", or what stands in for one unknown. */
export function heldName(held: HeldPrecursor, names: ReadonlyMap<string, string>): string {
  if (held.kind === "unread") return "Load game data to see it";
  const key = heldKey(held);
  if (key !== null) return names.get(key) ?? key;
  return held.kind === "other" ? "One Galaxy Forge doesn't know" : NO_PRECURSOR_LABEL;
}

/** Each precursor's name by its key, as the legend names it. */
export function precursorNames(regions: readonly PrecursorChoice[]): Map<string, string> {
  return new Map(regions.map((region) => [region.key, region.name]));
}

/** The search row's name for an empire: "United Nations of Earth — Precursor: None". */
export function searchRowName(
  empire: string,
  held: HeldPrecursor,
  names: ReadonlyMap<string, string>,
): string {
  return `${empire} — Precursor: ${heldName(held, names)}`;
}

/** What the search row says under its name. */
export const SEARCH_ROW_SUBLINE = "Opens the Precursor block";

const PRECURSOR_WORD = "precursor";
/** The shortest text that searches for precursors, so two letters don't list the empires. */
const MIN_SEARCH = 3;

/** Whether `text` searches for precursors: the word itself, or a precursor's name. */
export function searchesPrecursors(text: string, regions: readonly PrecursorChoice[]): boolean {
  const typed = text.trim().toLowerCase();
  if (typed.length < MIN_SEARCH) return false;
  if (PRECURSOR_WORD.startsWith(typed) || typed.includes(PRECURSOR_WORD)) return true;
  return regions.some((region) => region.name.toLowerCase().includes(typed));
}

/** The system page's link that opens an empire's block with `precursor` chosen. */
export interface GiveLink {
  country: number;
  precursor: string;
  text: string;
}

/**
 * The links under a system's Precursor regions: one per human empire with no precursor and per
 * region of `regions` the system is in that the install's intro can give.
 */
export function giveLinks(
  inRegions: readonly string[],
  empires: readonly EmpirePrecursor[],
  options: readonly PrecursorOption[],
  empireName: (country: number) => string,
): GiveLink[] {
  const given = options.filter(
    (option) => option.disabledReason === undefined && inRegions.includes(option.key),
  );
  return empires
    .filter((empire) => empire.held.kind === "none")
    .flatMap((empire) =>
      given.map((option) => ({
        country: empire.country,
        precursor: option.key,
        text: `Give ${empireName(empire.country)} ${option.name}`,
      })),
    );
}

/**
 * Whether a system of precursor `key`'s region lies within `NEAR_JUMPS` hyperlane jumps of
 * country `country`'s systems, or of its capital where it owns none. True for an empire with
 * neither, which has no space to be near.
 */
export function regionNearEmpire(
  systems: ReadonlyMap<number, SystemNode>,
  country: number,
  capital: number | null,
  key: string,
): boolean {
  const owned = [...systems.values()].filter((s) => s.owner === country).map((s) => s.id);
  const from = owned.length > 0 ? owned : capital === null ? [] : [capital];
  if (from.length === 0) return true;
  for (const [id, jumps] of jumpsFrom(systems, from)) {
    if (jumps > NEAR_JUMPS) continue;
    if (systems.get(id)?.flags.some((flag) => flag.name === key) === true) return true;
  }
  return false;
}

/** The line under the select when the chosen precursor has no region near the empire's space. */
export function notNearLine(name: string): string {
  return `No ${name} systems near your space`;
}
