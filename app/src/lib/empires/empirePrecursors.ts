import type { CountryNode } from "../../generated/CountryNode";
import type { EmpirePrecursor } from "../../generated/EmpirePrecursor";
import type { EmpirePrecursors } from "../../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../../generated/HeldPrecursor";
import type { PrecursorOffer } from "../../generated/PrecursorOffer";
import type { PrecursorPlaces } from "../../generated/PrecursorPlaces";
import type { PrecursorPlanetChoice } from "../../generated/PrecursorPlanetChoice";
import type { PrecursorPlanetRefusal } from "../../generated/PrecursorPlanetRefusal";
import type { PrecursorRefusal } from "../../generated/PrecursorRefusal";
import type { SystemNode } from "../../generated/SystemNode";
import type { TakenBy } from "../../generated/TakenBy";
import { templateName } from "../names";
import { jumpsFrom, jumpsText } from "../planetMove";
import { t, type MessageKey } from "../i18n";
import { listed } from "../text";
import type { PrecursorChoice } from "./precursors";

/** How many hyperlane jumps from an empire's systems a region system counts as near its space. */
export const NEAR_JUMPS = 5;

/** What an empire's precursor lines show when it has none. */
export const NO_PRECURSOR_LABEL: MessageKey = "edits.precursors.none";

/** The picker's line for each precursor the replay refuses, as a player reads it. */
const REFUSALS: Record<PrecursorRefusal, MessageKey> = {
  no_intro: "edits.precursors.refused_no_intro",
  many_intros: "edits.precursors.refused_many_intros",
  unwritable: "edits.precursors.refused_unwritable",
};

/** Why a precursor's row is locked once its chain has gone on. */
export const PROGRESSED_REASON: MessageKey = "edits.precursors.progressed_reason";

/** Why a precursor that came another way is shown read-only. */
export const OTHER_REASON: MessageKey = "edits.precursors.other_reason";

/** An empire's name as the precursor lines show it, by its number where the galaxy lacks it. */
export function empireName(countries: ReadonlyMap<number, CountryNode>, id: number): string {
  const node = countries.get(id);
  return node === undefined
    ? t("edits.precursors.empire_fallback", { id: String(id) })
    : templateName(node);
}

/** One line of the Add precursor picker: a precursor with a region here, or why it can't be chosen. */
export interface PrecursorOption {
  key: string;
  name: string;
  /** The picker's line: the name, and who has it where only one empire can. */
  label: string;
  /** Its place in the install's definitions, for its map colour. */
  index: number;
  /** What its start places on a planet, so that giving it needs one; absent when it needs none. */
  places?: PrecursorPlaces;
  disabledReason?: string;
}

/**
 * Who has a precursor only one empire of a galaxy can have, as the picker's line ends, and why
 * country `country` can't be given it; null where `country` holds it itself.
 */
function takenLine(
  by: TakenBy,
  name: string,
  country: number | null,
  nameOf: (country: number) => string,
): { holder: string; reason?: string } | null {
  switch (by.kind) {
    case "given":
      if (by.country === country) return null;
      return {
        holder: nameOf(by.country),
        reason: t("edits.precursors.only_one_given", { name, holder: nameOf(by.country) }),
      };
    case "reserved":
      return {
        holder: t("errors.reason.precursor_reserved", { empire: nameOf(by.country) }),
        reason:
          by.country === country
            ? undefined
            : t("edits.precursors.only_one_reserved", { name, holder: nameOf(by.country) }),
      };
    case "unknown":
      return {
        holder: t("edits.precursors.another_empire"),
        reason: t("edits.precursors.only_one_unknown", { name }),
      };
    default:
      return by satisfies never;
  }
}

/**
 * The precursors that can be offered to country `country`: those with a region in the galaxy as
 * it was opened, in definition order, each disabled with its reason where the install's intro
 * can't give it or another empire has the one an empire can have.
 */
export function precursorOptions(
  regions: readonly PrecursorChoice[],
  read: Pick<EmpirePrecursors, "offers" | "taken">,
  country: number | null,
  nameOf: (country: number) => string,
): PrecursorOption[] {
  const byKey = new Map(read.offers.map((offer) => [offer.key, offer]));
  const takenBy = new Map(read.taken.map((taken) => [taken.key, taken.by]));
  return regions.flatMap((region) => {
    const offer = byKey.get(region.key);
    if (offer === undefined) return [];
    const option: PrecursorOption = {
      key: region.key,
      name: region.name,
      label: region.name,
      index: region.index,
    };
    if (offer.places !== undefined) option.places = offer.places;
    const by = takenBy.get(region.key);
    const taken = by === undefined ? null : takenLine(by, region.name, country, nameOf);
    if (taken !== null) {
      option.label = t("edits.precursors.option_taken", {
        name: region.name,
        holder: taken.holder,
      });
    }
    const reason = offer.refused !== undefined ? t(REFUSALS[offer.refused]) : taken?.reason;
    if (reason !== undefined) option.disabledReason = reason;
    return [option];
  });
}

/** Why a planet can't take a precursor's start, as its line in the Planet row says on hover. */
const PLANET_REFUSALS: Record<PrecursorPlanetRefusal["kind"], MessageKey> = {
  dig_site: "edits.precursors.planet_has_dig_site",
  anomaly: "edits.precursors.planet_has_anomaly",
};

/** One line of the Planet row: "Kel — Barren World, 3 jumps", or why it can't be chosen. */
export interface PlanetOption {
  body: number;
  label: string;
  disabledReason?: string;
}

/** The Planet row's lines, in the order the planets came: nearest the empire's capital first. */
export function planetOptions(planets: readonly PrecursorPlanetChoice[]): PlanetOption[] {
  return planets.map((planet) => {
    const kind = t("edits.precursors.planet_kind", { name: planet.name, class: planet.class_name });
    const option: PlanetOption = {
      body: planet.body,
      label:
        planet.jumps === undefined
          ? kind
          : t("edits.precursors.planet_label", { kind, jumps: jumpsText(planet.jumps) }),
    };
    if (planet.refused !== undefined)
      option.disabledReason = t(PLANET_REFUSALS[planet.refused.kind]);
    return option;
  });
}

/** The planets a precursor's start can go on as read, or why the read failed. */
export type PlanetsRead =
  { kind: "read"; planets: readonly PrecursorPlanetChoice[] } | { kind: "failed"; message: string };

/** The Planet row's label: what the start places on the planet. */
export function placeLabel(places: PrecursorPlaces): string {
  switch (places.kind) {
    case "dig_site":
      return t("edits.precursors.place_dig_site");
    case "anomaly":
      return t("edits.precursors.place_anomaly");
    case "marks":
      return t("edits.precursors.place_planet");
    default:
      return places satisfies never;
  }
}

/** The line under the Precursor row while a precursor `name` waits on its planet. */
export function placeHint(name: string, places: PrecursorPlaces): string {
  switch (places.kind) {
    case "dig_site":
      return t("edits.precursors.hint_dig_site", { name });
    case "anomaly":
      return t("edits.precursors.hint_anomaly", { name });
    case "marks":
      return t("edits.precursors.hint_marks", { name });
    default:
      return places satisfies never;
  }
}

/** What the Planet row shows while the planets are read, and when the read failed. */
export const READING_PLANETS: MessageKey = "edits.precursors.reading_planets";
export const PLANETS_FAILED: MessageKey = "edits.precursors.planets_failed";
/** The Planet row before a planet is chosen. */
export const CHOOSE_PLANET: MessageKey = "edits.precursors.choose_planet";

/**
 * The planet Give sends: the one the player picked while it is still listed and free, else the
 * row's first; null while reading, after a failed read, or where no planet can take it.
 */
export function chosenPlanet(
  read: PlanetsRead | null,
  picked: number | null,
  system: number | null,
): number | null {
  if (read?.kind !== "read") return null;
  const free = read.planets.some((p) => p.body === picked && p.refused === undefined);
  return free ? picked : defaultPlanet(read.planets, system);
}

/** Why Give can't be clicked yet for precursor `name`, whose start places `places`; null when it can. */
export function giveBlocked(
  read: PlanetsRead | null,
  body: number | null,
  name: string,
  places: PrecursorPlaces,
): string | null {
  if (read === null) return t(READING_PLANETS);
  if (read.kind === "failed") return t(PLANETS_FAILED);
  if (body !== null) return null;
  if (read.planets.length === 0) return t("edits.precursors.no_planet_takes_it", { name });
  if (read.planets.every((p) => p.refused !== undefined)) {
    return t(
      places.kind === "anomaly"
        ? "edits.precursors.every_planet_has_anomaly"
        : "edits.precursors.every_planet_has_dig_site",
      { name },
    );
  }
  return t("edits.precursors.choose_planet_first");
}

/**
 * The planet the Planet row starts on: the first that can take the start in system `system`
 * where one is given and has one, else the first anywhere; null where none can.
 */
export function defaultPlanet(
  planets: readonly PrecursorPlanetChoice[],
  system: number | null,
): number | null {
  const open = planets.filter((planet) => planet.refused === undefined);
  const here = system === null ? undefined : open.find((planet) => planet.system === system);
  return (here ?? open[0])?.body ?? null;
}

/** What an empire holds of the precursors: each one, or null where game data hasn't been read. */
export type HeldPrecursors = readonly HeldPrecursor[] | null;

/** The precursor keys an empire holds, whichever way each came; empty for none or not read. */
export function heldKeys(held: HeldPrecursors): string[] {
  return held === null ? [] : held.map((one) => one.precursor);
}

/** The empire's precursors as a line names them: their names, "None", or that game data is needed. */
export function heldName(held: HeldPrecursors, names: ReadonlyMap<string, string>): string {
  if (held === null) return t("edits.precursors.needs_game_data");
  if (held.length === 0) return t(NO_PRECURSOR_LABEL);
  return listed(
    held.map((one) => names.get(one.precursor) ?? one.precursor),
    "comma",
  );
}

/** The options the Add precursor picker lists for an empire: those it doesn't hold. */
export function addOptions(
  options: readonly PrecursorOption[],
  held: HeldPrecursors,
): PrecursorOption[] {
  const keys = heldKeys(held);
  return options.filter((option) => !keys.includes(option.key));
}

/**
 * The line under an empire's precursors naming the two or more it holds that the game's catch-up
 * events serve, as their offers say: those events help only one of them. Null for fewer.
 */
export function catchUpHint(
  held: HeldPrecursors,
  offers: readonly PrecursorOffer[],
  names: ReadonlyMap<string, string>,
): string | null {
  const caught = new Set(offers.filter((offer) => offer.catch_up === true).map((o) => o.key));
  const shared = heldKeys(held)
    .filter((key) => caught.has(key))
    .map((key) => names.get(key) ?? key);
  if (shared.length < 2) return null;
  return t(
    shared.length === 2 ? "edits.precursors.catch_up_other" : "edits.precursors.catch_up_others",
    { names: listed(shared, "and") },
  );
}

/** Each precursor's name by its key, as the legend names it. */
export function precursorNames(regions: readonly PrecursorChoice[]): Map<string, string> {
  return new Map(regions.map((region) => [region.key, region.name]));
}

/** The search row's name for an empire: "United Nations of Earth — Precursor: None". */
export function searchRowName(
  empire: string,
  held: HeldPrecursors,
  names: ReadonlyMap<string, string>,
): string {
  return t(
    held !== null && held.length > 1
      ? "edits.precursors.search_row_many"
      : "edits.precursors.search_row_one",
    { empire, held: heldName(held, names) },
  );
}

/** What the search row says under its name. */
export const SEARCH_ROW_SUBLINE: MessageKey = "edits.precursors.search_row_subline";

/** The English word, which also searches for precursors in a translation. */
const ENGLISH_WORD = "precursor";
/** The shortest part of a word that searches for precursors, so two letters don't list the empires. */
const MIN_SEARCH = 3;

/**
 * Whether `text` searches for precursors: the word in the language shown or in English, or a
 * precursor's name.
 */
export function searchesPrecursors(text: string, regions: readonly PrecursorChoice[]): boolean {
  const typed = text.trim().toLowerCase();
  const words = [t("edits.precursors.search_word").toLowerCase(), ENGLISH_WORD];
  const names = regions.map((region) => region.name.toLowerCase());
  if (words.includes(typed) || names.includes(typed)) return true;
  if (typed.length < MIN_SEARCH) return false;
  if (words.some((word) => word.startsWith(typed) || typed.includes(word))) return true;
  return names.some((name) => name.includes(typed));
}

/** The system page's link that opens an empire's block with `precursor` chosen. */
export interface GiveLink {
  country: number;
  precursor: string;
  text: string;
}

/**
 * The links under a system's Precursor regions: one per human empire whose precursors were read
 * and per region the system is in that the empire doesn't hold and could be given, as `optionsOf`
 * lists them.
 */
export function giveLinks(
  inRegions: readonly string[],
  empires: readonly EmpirePrecursor[],
  optionsOf: (country: number) => readonly PrecursorOption[],
  nameOf: (country: number) => string,
): GiveLink[] {
  return empires
    .filter((empire) => empire.held !== null)
    .flatMap((empire) =>
      addOptions(optionsOf(empire.country), empire.held)
        .filter((option) => option.disabledReason === undefined && inRegions.includes(option.key))
        .map((option) => ({
          country: empire.country,
          precursor: option.key,
          text: t("edits.precursors.give_link", {
            empire: nameOf(empire.country),
            precursor: option.name,
          }),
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

/** The line under the precursors when one of them has no region near the empire's space. */
export function notNearLine(name: string): string {
  return t("edits.precursors.not_near", { name });
}
