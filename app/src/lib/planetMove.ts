/**
 * Moving and copying save planets between systems: where a click in the system view places a
 * lone planet, and every sentence the menus, the bar and the inspector say about a cut or a copy
 * and its paste. Names come in resolved.
 */

import type { Lane } from "../generated/Lane";
import type { OrbitPlacement } from "../generated/OrbitPlacement";
import type { PlanetMoveWarning } from "../generated/PlanetMoveWarning";
import type { PlanetRefusal } from "../generated/PlanetRefusal";
import { polarAbout, wrapDegrees } from "./details/orbits";
import { msg, t, type MessageKey, type MessageRef } from "./i18n";

/** A cut planet as the copy names it: a moon cut without its planet arrives as a planet. */
export interface MovedPlanet {
  name: string;
  moon: boolean;
}

/** The names a warning reads out, by id. */
export interface WarningNames {
  planet(id: number): string;
  country(id: number): string;
}

/** Where a planet pasted at the system-view point (x, y), relative to the centre, goes. */
export function placementAt(x: number, y: number): OrbitPlacement {
  const { radius, angle } = polarAbout({ x, y }, { x: 0, y: 0 });
  return { radius: Math.round(radius), angle: Math.round(angle) % 360 };
}

/** `orbit 108 · 20°`. */
export function orbitText(at: OrbitPlacement): string {
  return t("edits.planet_move.orbit", {
    radius: String(Math.round(at.radius)),
    angle: String(Math.round(wrapDegrees(at.angle)) % 360),
  });
}

/** `first`, and how many others stand behind it: `… (and 2 more)`. */
export function andMore(first: string, total: number): string {
  return total > 1 ? t("edits.planet_move.and_more", { first, rest: total - 1 }) : first;
}

/** What the planets are called: the one planet's name, else the count. */
function what(planets: readonly MovedPlanet[]): string {
  return planets.length === 1 ? planets[0].name : t("counts.planet", { n: planets.length });
}

/** Whether the one body is a moon, which arrives as a planet. */
function asPlanet(planets: readonly MovedPlanet[]): boolean {
  return planets.length === 1 && planets[0].moon;
}

/** The status bar's hint while planets are cut. */
export const PASTE_HINT: MessageKey = "edits.planet_move.paste_hint";

/** The status bar while planets are cut: `3 planets cut`. */
export function cutCountLabel(count: number): string {
  return t("edits.planet_move.cut_count", { n: count });
}

/** The status bar while bodies, or fleets, are selected in the system view. */
export function selectedHint(count: number, fleets: boolean, clearKey: string): string {
  return t(fleets ? "edits.fleet_move.selected_hint" : "edits.planet_move.selected_hint", {
    n: count,
    key: clearKey,
  });
}

/** Why Paste is refused in the system the planets stand in: `These planets are already in Meissa`. */
export function alreadyThere(planets: readonly MovedPlanet[], system: string): string {
  return planets.length === 1
    ? t("edits.planet_move.already_there_one", { name: planets[0].name, system })
    : t("edits.planet_move.already_there", { system });
}

/** The Cut item and button: `Cut 3 planets`, or the one body's name, `Cut Fatis I`. */
export function cutLabel(planets: readonly MovedPlanet[]): string {
  return t("edits.planet_move.cut", { what: what(planets) });
}

/** The Copy item: `Copy 3 planets`, or the one body's name, `Copy Fatis I`. */
export function copyLabel(planets: readonly MovedPlanet[]): string {
  return t("edits.planet_move.copy", { what: what(planets) });
}

/** The bar while planets are copied: `3 planets copied`, `Luna copied as a planet`. */
export function copiedLabel(planets: readonly MovedPlanet[]): string {
  if (planets.length > 1) return copyCountLabel(planets.length);
  return t(asPlanet(planets) ? "edits.planet_move.copied_as_planet" : "edits.planet_move.copied", {
    what: what(planets),
  });
}

/** The status bar while planets are copied: `3 planets copied`. */
export function copyCountLabel(count: number): string {
  return t("edits.planet_move.copy_count", { n: count });
}

/** The bar while planets are cut: `Moving 3 planets from Meissa`. */
export function movingLabel(planets: readonly MovedPlanet[], from: string): string {
  return t(asPlanet(planets) ? "edits.planet_move.moving_as_planet" : "edits.planet_move.moving", {
    what: what(planets),
    from,
  });
}

/**
 * The Paste item: `Paste 3 planets here`; a lone planet at a clicked point gives the orbit,
 * `Paste Meissa II here (orbit 108 · 20°)`, and a lone moon says it arrives as a planet.
 */
export function pasteLabel(planets: readonly MovedPlanet[], at?: OrbitPlacement | null): string {
  const orbit = at && planets.length === 1 ? orbitText(at) : null;
  const args = { what: what(planets), orbit: orbit ?? "" };
  if (asPlanet(planets)) {
    return t(
      orbit === null ? "edits.planet_move.paste_as_planet" : "edits.planet_move.paste_as_planet_at",
      args,
    );
  }
  return t(orbit === null ? "edits.planet_move.paste" : "edits.planet_move.paste_at", args);
}

const OWNER_WARNINGS: Readonly<Record<PlanetMoveWarning["kind"], MessageKey>> = {
  colony: "edits.planet_move.warning_colony",
  station: "edits.planet_move.warning_station",
  megastructure: "edits.planet_move.warning_megastructure",
};

/** What the game does with one colony, station or megastructure the move takes to a new system. */
export function warningText(warning: PlanetMoveWarning, names: WarningNames): string {
  const planet = names.planet(warning.planet);
  if (warning.new_owner === null) return t("edits.planet_move.warning_unowned", { planet });
  return t(OWNER_WARNINGS[warning.kind], { planet, country: names.country(warning.new_owner) });
}

/** Every warning, one line each, as the hover lists them. */
export function warningLines(
  warnings: readonly PlanetMoveWarning[],
  names: WarningNames,
): string[] {
  return warnings.map((w) => warningText(w, names));
}

/** The line under Paste: the first warning and how many more; null with none. */
export function warningLine(
  warnings: readonly PlanetMoveWarning[],
  names: WarningNames,
): string | null {
  return warnings.length === 0 ? null : andMore(warningText(warnings[0], names), warnings.length);
}

/** Why a set cannot be cut: the first refusal and how many more; null with none. */
export function refusalLine(refused: readonly PlanetRefusal[]): MessageRef | null {
  if (refused.length === 0) return null;
  const first = refused[0].reason;
  return refused.length === 1
    ? first
    : msg("edits.planet_move.and_more", { first, rest: refused.length - 1 });
}

/** The summary's count line: `3 planets · 2 moons come along`, and which planet a lone moon leaves. */
export function selectionLine(
  planets: number,
  moonsAlong: number,
  leaving: readonly { moon: string; planet: string }[],
): string {
  const parts = [t("counts.planet", { n: planets })];
  if (moonsAlong > 0) parts.push(t("edits.planet_move.moons_along", { n: moonsAlong }));
  if (leaving.length > 0) {
    const leaves = t("edits.planet_move.leaves", {
      moon: leaving[0].moon,
      planet: leaving[0].planet,
    });
    parts.push(andMore(leaves, leaving.length));
  }
  return parts.join(" · ");
}

/** The inspector's hint under Cut: where else it is, or what to do once these planets are cut. */
export function cutHint(cut: boolean): string {
  return t(cut ? "edits.planet_move.hint_cut" : "edits.planet_move.hint_uncut");
}

/** `1 jump`, `2 jumps`. */
export function jumpsText(jumps: number): string {
  return t("counts.jump", { n: jumps });
}

/**
 * How many hyperlane jumps each system reachable from `from` is away, `from` itself at 0; from
 * several systems, the jumps from the nearest of them.
 */
export function jumpsFrom(
  systems: ReadonlyMap<number, { lanes: readonly Pick<Lane, "to">[] }>,
  from: number | readonly number[],
): Map<number, number> {
  let ring = typeof from === "number" ? [from] : [...from];
  const jumps = new Map(ring.map((id) => [id, 0]));
  for (let step = 1; ring.length > 0; step++) {
    const next: number[] = [];
    for (const id of ring) {
      for (const { to } of systems.get(id)?.lanes ?? []) {
        if (jumps.has(to) || !systems.has(to)) continue;
        jumps.set(to, step);
        next.push(to);
      }
    }
    ring = next;
  }
  return jumps;
}

/**
 * `ids` nearest `from` first: by jumps, a system no lane reaches after every one that is, and
 * straight-line distance between equals.
 */
export function nearestFirst(
  ids: readonly number[],
  jumps: ReadonlyMap<number, number>,
  distance: (id: number) => number,
): number[] {
  const hops = (id: number) => jumps.get(id) ?? Number.POSITIVE_INFINITY;
  return [...ids].sort((a, b) => hops(a) - hops(b) || distance(a) - distance(b));
}

/** The bodies of `ids` that move of their own: a moon whose planet is among them comes along. */
export function movingBodies(
  ids: readonly number[],
  parentOf: (id: number) => number | null,
): number[] {
  const picked = new Set(ids);
  return ids.filter((id) => {
    const parent = parentOf(id);
    return parent === null || !picked.has(parent);
  });
}
