/** What the app says of the systems in My systems, and of one about to be saved there. */
import type { BodyName } from "../generated/BodyName";
import type { LeftBehind } from "../generated/LeftBehind";
import type { LeftKind } from "../generated/LeftKind";
import type { MissingContent } from "../generated/MissingContent";
import type { MissingKind } from "../generated/MissingKind";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { SavedSystemPick } from "../generated/SavedSystemPick";
import type { SystemDetails } from "../generated/SystemDetails";
import { isRingSectionClass } from "./details/spawnFacts";
import { msg, t, type MessageKey } from "./i18n";
import { displayNameIn, type Names } from "./names";
import { listed } from "./text";

/** A saved system's name as the player reads it. */
export function savedName(names: Names, name: BodyName): string {
  return "Typed" in name ? name.Typed : displayNameIn(names, name.Fixed);
}

/** The keys among `of` the game has a name for. */
export function savedNameKeys(of: readonly BodyName[]): string[] {
  return of.flatMap((name) => ("Fixed" in name ? [name.Fixed] : []));
}

/** Two names are one when the core says so: trimmed, whatever their case. */
function folded(name: string): string {
  return name.trim().toLowerCase();
}

/** The one of `saved` that is called `name` already. */
export function namedAlready(
  saved: readonly SavedSystemPick[],
  names: Names,
  name: string,
): SavedSystemPick | null {
  return saved.find((pick) => folded(savedName(names, pick.name)) === folded(name)) ?? null;
}

/** What a system's file is offered as, less what no file name can hold. */
export function exportName(name: string): string {
  // eslint-disable-next-line no-control-regex
  return `${name.replace(/[<>:"/\\|?*\u0000-\u001f]/g, "_")}.json`;
}

const LEFT_COUNTS: Record<LeftKind, MessageKey> = {
  colony: "counts.colony",
  starbase: "counts.starbase",
  fleet: "counts.fleet_or_station",
  megastructure: "counts.megastructure",
  habitat: "counts.habitat",
  ring_section: "counts.ring_world_section",
  anomaly: "counts.anomaly",
  dig_site: "counts.dig_site",
  wormhole: "counts.wormhole",
  astral_rift: "counts.astral_rift",
  system_modifier: "counts.system_modifier",
  body: "counts.body",
  ambient_object: "counts.ambient_object",
};

/** "1 colony, 3 fleets and stations": what of a system isn't saved with it. */
export function leftText(left: readonly LeftBehind[]): string {
  return listed(
    left.map(({ kind, count }) => t(LEFT_COUNTS[kind], { n: count })),
    "comma",
  );
}

/** "6, and 4 moons": the planets saved with a system. */
export function keptPlanets(planets: number, moons: number): string {
  if (moons === 0) return String(planets);
  return t("fields.saved_system.planets_and_moons", {
    planets: String(planets),
    moons: msg("counts.moon", { n: moons }),
  });
}

/**
 * How many moons are saved with a system. A habitat, which is no moon, is among what the system
 * comes with, as a ring world is; what orbits it or a section of the ring stays behind.
 */
export function keptMoons(
  { planets }: SystemDetails,
  classes: ReadonlyMap<string, PlanetClassView>,
): number {
  const structure = (planetClass: string) => {
    const change = classes.get(planetClass)?.change;
    return (
      isRingSectionClass(planetClass, classes) ||
      (typeof change === "object" && "structure" in change)
    );
  };
  const hosts = new Set(
    planets.filter((body) => body.role !== "moon" && !structure(body.class)).map((b) => b.id),
  );
  return planets.filter(
    (body) =>
      body.role === "moon" &&
      !structure(body.class) &&
      (body.parent === null || hosts.has(body.parent)),
  ).length;
}

/** What the game shows in place of each kind of content it doesn't have. */
const EFFECTS: Record<MissingKind, MessageKey> = {
  star_class: "edits.saved_system.effect.star_class",
  planet_class: "edits.saved_system.effect.planet_class",
  deposit: "edits.saved_system.effect.deposit",
  modifier: "edits.saved_system.effect.modifier",
  planet_feature: "edits.saved_system.effect.planet_feature",
  asteroid_belt: "edits.saved_system.effect.asteroid_belt",
  anomaly: "edits.saved_system.effect.anomaly",
  dig_site: "edits.saved_system.effect.dig_site",
  megastructure: "edits.saved_system.effect.megastructure",
};

/**
 * What a system needs that isn't loaded, its mods named where the file says them, and whether that
 * may not be all; then what the player will see without it, a sentence for each kind. Nothing where
 * it needs nothing more.
 */
export function missingLines(missing: readonly MissingContent[]): string[] {
  if (missing.length === 0) return [];
  const mods = [...new Set(missing.flatMap(({ source }) => source ?? []))];
  const needs =
    mods.length === 0
      ? t("edits.saved_system.needs_unknown")
      : t("edits.saved_system.needs_mods", { mods: listed(mods, "and"), n: mods.length });
  const unsaid = mods.length > 0 && missing.some(({ source }) => source === null);
  const more = unsaid ? [t("edits.saved_system.needs_more")] : [];
  const kinds = new Set(missing.map(({ kind }) => kind));
  return [needs, ...more, ...[...kinds].map((kind) => t(EFFECTS[kind]))];
}
