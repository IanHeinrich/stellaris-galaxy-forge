import type { PlanetClassView } from "../../../generated/PlanetClassView";
import { bodyLook } from "../../../map/system/look";

/** How a planet looks, apart from its class. */
export interface PlanetLook {
  /** The model it has in place of its class's own; null for the class's. */
  model: string | null;
  /** The landscape it has in place of its class's own; null for the class's. */
  landscape: string | null;
  ring: boolean;
}

/** Which parts of its look a planet can take. */
export type LookParts = Readonly<Record<keyof PlanetLook, boolean>>;

/** A picture of a planet. */
export interface PlanetPicture {
  /** Its texture key; null where there is none. */
  art: string | null;
  /** The planet is in the middle with room for a ring about it, where any other fills its picture. */
  framed: boolean;
}

/** How wide the planet is in its large picture, and a landscape in its own, in pixels. */
const PLANET_PX = 512;
const LANDSCAPE_PX = 800;

/** The class's own picture, small: `seed` breaks a shattered world apart, as its id does. */
function classPicture(
  planetClass: string,
  view: PlanetClassView | undefined,
  seed: number,
): PlanetPicture {
  const { surfaceKeys, shattered } = bodyLook({
    planetClass,
    starClass: null,
    drawn: view === undefined,
    flat: view?.flat_art === true,
    hidden: view?.hidden_model === true,
    asteroid: view?.asteroid === true,
    shatterSeed: view?.shattered === true ? seed : null,
  });
  if (surfaceKeys.length > 0) return { art: surfaceKeys[0], framed: !shattered };
  return { art: view?.icon_sprite ? `sprite:${view.icon_sprite}` : null, framed: false };
}

/** The small picture of `model`, or of the class's own where it is null. */
export function modelThumb(
  planetClass: string,
  view: PlanetClassView | undefined,
  seed: number,
  model: string | null,
): string | null {
  return model === null ? classPicture(planetClass, view, seed).art : `planet_model:${model}`;
}

/** The large picture of a planet of `planetClass` with `look`, in its class's atmosphere. */
export function planetPicture(
  planetClass: string,
  view: PlanetClassView | undefined,
  seed: number,
  { model, ring }: PlanetLook,
): PlanetPicture {
  const own = classPicture(planetClass, view, seed);
  if (model === null && !own.framed) return own;
  const small = model === null ? own.art : `planet_model:${model}`;
  return { art: `${small}${ring ? ":ring" : ""}:haze:${planetClass}:px${PLANET_PX}`, framed: true };
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): string {
  return `${art}:px${LANDSCAPE_PX}`;
}
