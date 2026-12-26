import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { PlanetLook } from "../../../lib/details/picker";
import { bodyModelKey } from "../../../lib/megastructures/structures";
import { planetIconKeys, planetLook, type BodyLook } from "../../../map/system/look";

/** What a planet's pictures read of it besides its look: its class and what is its own. */
export type LookPlanet = Pick<PlanetSummary, "id" | "class" | "entity" | "culture">;

/** Which parts of its look a planet can take. */
export type LookParts = Readonly<Record<keyof PlanetLook, boolean>>;

/** A picture of a planet. */
export interface PlanetPicture {
  /** Its texture keys, the first that renders shown. */
  keys: readonly string[];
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

/**
 * The texture keys `look` is drawn from, a built world's model at most `px` pixels along its longer
 * side. A `model` chosen shows as itself or not at all, and the class's own falls back on its icon.
 * On a built world a planet's surface comes first, as its model bakes to an empty picture.
 */
function keysOf(
  look: BodyLook,
  view: PlanetClassView | undefined,
  model: string | null,
  px: number,
): string[] {
  const icon = model === null ? planetIconKeys(view).large : [];
  if (look.model === null) return [...look.surfaceKeys.slice(0, 1), ...icon];
  const surface = model === null ? [] : [`planet_model:${model}`];
  return [...surface, `${look.model}:px${px}`, ...icon];
}

/** The small picture of `planet` with `model`, or its class's own where it is null. */
export function modelThumb(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  model: string | null,
): readonly string[] {
  return keysOf(drawnAs(planet, view, model), view, model, MODEL_THUMB_PX);
}

/** The large picture of `planet` with `look`: a disc in its class's atmosphere, or its model. */
export function planetPicture(
  planet: LookPlanet,
  view: PlanetClassView | undefined,
  { model, ring }: Pick<PlanetLook, "model" | "ring">,
): PlanetPicture {
  const look = drawnAs(planet, view, model);
  if (look.model === null && !look.shattered && look.surfaceKeys.length > 0) {
    const dress = `${ring ? ":ring" : ""}:haze:${planet.class}:px${PLANET_PX}`;
    return { keys: [`${look.surfaceKeys[0]}${dress}`], framed: true, ring: false };
  }
  const keys = keysOf(look, view, model, PLANET_PX);
  // The system view draws a model alone, with no ring about it.
  return { keys, framed: false, ring: ring && look.model === null };
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): string {
  return `${art}:px${LANDSCAPE_PX}`;
}
