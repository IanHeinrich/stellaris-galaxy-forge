import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { PlanetLook } from "../../../lib/details/picker";
import { bodyModelKey } from "../../../lib/megastructures/structures";
import { drawnFrom, planetIconKeys, planetLook, type BodyLook } from "../../../map/system/look";

/** What a planet's pictures read of it besides its look: its class and what is its own. */
export type LookPlanet = Pick<PlanetSummary, "id" | "class" | "entity" | "culture">;

/** Which parts of its look a planet can take. */
export type LookParts = Readonly<Record<keyof PlanetLook, boolean>>;

/** A large picture, of a planet or its landscape. */
export interface PlanetPicture {
  /** Its texture key. */
  key: string;
  /** The planet is in the middle with room for a ring about it, where any other fills its picture. */
  framed: boolean;
  /** It has a ring that its texture doesn't show. */
  ring: boolean;
}

/** How wide a planet is in its large picture, a 3D model in its small one, and a landscape. */
const PLANET_PX = 512;
const MODEL_THUMB_PX = 128;
const LANDSCAPE_PX = 800;

/** `planet` with `model`, or its class's own where that is null, as the system view draws it. */
function drawnAs(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  model: string | null,
): BodyLook {
  const { id, entity = 0, culture } = planet;
  const bodyModel = bodyModelKey(view, { entity_name: model ?? undefined, culture }, null);
  return planetLook(planet.class, view, { id, entity, model, bodyModel });
}

/**
 * The texture keys of the small picture of `planet` with `model`, or its class's own where it is
 * null: the first that can be made is shown, as the system view shows a model with none as its class.
 */
export function modelThumb(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  model: string | null,
): readonly string[] {
  const look = drawnAs(planet, view, model);
  const art = drawnFrom(look).map(({ key, of }) =>
    of === "model" || of === "namedModel" ? `${key}:px${MODEL_THUMB_PX}` : key,
  );
  return [...art, ...planetIconKeys(view).large];
}

/**
 * The large pictures of `planet` with `look`, the first that can be made shown: a built world's
 * model, the model it names, its class's disc, then its class's icon.
 */
export function planetPictures(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  { model, ring }: Pick<PlanetLook, "model" | "ring">,
): readonly PlanetPicture[] {
  const look = drawnAs(planet, view, model);
  const dress = `${ring ? ":ring" : ""}:haze:${planet.class}:px${PLANET_PX}`;
  const pictures = drawnFrom(look).map(({ key, of }): PlanetPicture => {
    // The system view draws a built world's model alone, with no ring about it.
    if (of === "model") return { key: `${key}:px${PLANET_PX}`, framed: false, ring: false };
    if (of === "namedModel") return { key: `${key}:px${PLANET_PX}`, framed: false, ring };
    if (of === "class" && look.shattered) return { key, framed: false, ring };
    return { key: `${key}${dress}`, framed: true, ring: false };
  });
  const icons = planetIconKeys(view).large;
  return [...pictures, ...icons.map((key) => ({ key, framed: false, ring }))];
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): PlanetPicture {
  return { key: `${art}:px${LANDSCAPE_PX}`, framed: false, ring: false };
}
