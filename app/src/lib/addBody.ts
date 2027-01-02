import type { BodyClassPick } from "../generated/BodyClassPick";
import type { PlanetSummary } from "../generated/PlanetSummary";
import { isStar, type StarFacts } from "./details/starBody";
import type { MessageKey } from "./i18n";

export const ADD_PLANET_LABEL: MessageKey = "edits.add_body.planet_here";
export const ADD_MOON_LABEL: MessageKey = "edits.add_body.moon";
export const CHOOSE_PLANET_LABEL: MessageKey = "edits.add_body.choose_planet";
export const CHOOSE_MOON_LABEL: MessageKey = "edits.add_body.choose_moon";
export const RANDOM_BODY_LABEL: MessageKey = "edits.add_body.random";
export const BODIES_NEED_GAME_DATA: MessageKey = "edits.add_body.needs_game_data";

/** `10–25`, the sizes a random body of the class is drawn from. */
export function sizeRange(pick: BodyClassPick): string {
  return pick.min_size === pick.max_size ? `${pick.min_size}` : `${pick.min_size}–${pick.max_size}`;
}

/**
 * Whether `planet` may take a new moon: a planet that orbits the primary or a companion star,
 * not a moon, a star or an asteroid. A habitat about a planet has no moon bit but takes none.
 */
export function takesMoons(
  planet: PlanetSummary,
  parent: PlanetSummary | undefined,
  { star, asteroid }: { star: boolean; asteroid: boolean },
): boolean {
  const aboutAStar =
    planet.parent === null || parent?.role === "star" || parent?.role === "primary";
  return !planet.moon && !star && !asteroid && aboutAStar;
}

/** The planets of `planets`, a system's, that may take a new moon. */
export function moonHosts(planets: readonly PlanetSummary[], facts: StarFacts): PlanetSummary[] {
  return planets.filter((planet) =>
    takesMoons(
      planet,
      planets.find((p) => p.id === planet.parent),
      {
        star: isStar(planet, facts),
        asteroid: facts.planetClasses.get(planet.class)?.asteroid === true,
      },
    ),
  );
}
