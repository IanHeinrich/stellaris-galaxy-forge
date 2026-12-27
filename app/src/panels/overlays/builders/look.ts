import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { PlanetLook } from "../../../lib/details/picker";
import { bodyModelKey } from "../../../lib/megastructures/structures";
import {
  drawnFrom,
  planetIconKeys,
  planetLook,
  type ArtStep,
  type BodyLook,
} from "../../../map/system/look";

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

/** The keys of a class's icon, for a planet with no `model` chosen, which shows as itself or not. */
const iconOf = (view: PlanetClassView | undefined, model: string | null): readonly string[] =>
  model === null ? planetIconKeys(view).large : [];

/** What a planet is drawn from as the system view draws it, a chosen `model` with no class behind it. */
const stepsOf = (look: BodyLook, model: string | null): readonly ArtStep[] =>
  drawnFrom(look).filter(({ of }) => model === null || of !== "class");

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
  const art = stepsOf(look, model).map(({ key, of }) =>
    of === "model" || of === "namedModel" ? `${key}:px${MODEL_THUMB_PX}` : key,
  );
  return [...art, ...iconOf(view, model)];
}

/**
 * The large pictures of `planet` with `look`, the first that can be made shown: a built world's
 * model, a disc in its class's atmosphere, then its icon.
 */
export function planetPictures(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  { model, ring }: Pick<PlanetLook, "model" | "ring">,
): readonly PlanetPicture[] {
  const look = drawnAs(planet, view, model);
  const dress = `${ring ? ":ring" : ""}:haze:${planet.class}:px${PLANET_PX}`;
  const pictures = stepsOf(look, model).map(({ key, of }): PlanetPicture => {
    // The system view draws a built world's model alone, with no ring about it.
    if (of === "model") return { key: `${key}:px${PLANET_PX}`, framed: false, ring: false };
    if (of === "namedModel") return { key: `${key}:px${PLANET_PX}`, framed: false, ring };
    if (of === "class" && look.shattered) return { key, framed: false, ring };
    return { key: `${key}${dress}`, framed: true, ring: false };
  });
  return [...pictures, ...iconOf(view, model).map((key) => ({ key, framed: false, ring }))];
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): PlanetPicture {
  return { key: `${art}:px${LANDSCAPE_PX}`, framed: false, ring: false };
}
