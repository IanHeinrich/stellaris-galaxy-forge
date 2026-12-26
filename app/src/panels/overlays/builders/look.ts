import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { PlanetLook } from "../../../lib/details/picker";
import { bodyModelKey } from "../../../lib/megastructures/structures";
import { planetIconKeys, planetLook, type BodyLook } from "../../../map/system/look";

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

/** How wide the planet is in its large picture, a built world in its small one and a landscape. */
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

/** The keys of a class's icon, for a planet with no `model` chosen, which shows as itself or not. */
const iconOf = (view: PlanetClassView | undefined, model: string | null): readonly string[] =>
  model === null ? planetIconKeys(view).large : [];

/**
 * The surfaces a planet is drawn from: of the `model` chosen, or else its class's, none for a built
 * world drawn in 3D.
 */
function surfacesOf(look: BodyLook): readonly string[] {
  if (look.named !== null) return [look.named];
  return look.model === null ? look.surfaceKeys : [];
}

/**
 * The texture keys of the small picture of `planet` with `model`, or its class's own where it is
 * null: the first that can be made is shown.
 */
export function modelThumb(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  model: string | null,
): readonly string[] {
  const look = drawnAs(planet, view, model);
  const built = look.model === null ? [] : [`${look.model}:px${MODEL_THUMB_PX}`];
  return [...surfacesOf(look), ...built, ...iconOf(view, model)];
}

/**
 * The large pictures of `planet` with `look`, the first that can be made shown: a disc in its
 * class's atmosphere, a built world's model, then its icon.
 */
export function planetPictures(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  { model, ring }: Pick<PlanetLook, "model" | "ring">,
): readonly PlanetPicture[] {
  const look = drawnAs(planet, view, model);
  const dress = `${ring ? ":ring" : ""}:haze:${planet.class}:px${PLANET_PX}`;
  const shards = look.shattered && look.named === null;
  const pictures = surfacesOf(look).map((key) =>
    shards ? { key, framed: false, ring } : { key: `${key}${dress}`, framed: true, ring: false },
  );
  // The system view draws a model alone, with no ring about it.
  if (look.model !== null)
    pictures.push({ key: `${look.model}:px${PLANET_PX}`, framed: false, ring: false });
  return [...pictures, ...iconOf(view, model).map((key) => ({ key, framed: false, ring }))];
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): PlanetPicture {
  return { key: `${art}:px${LANDSCAPE_PX}`, framed: false, ring: false };
}
