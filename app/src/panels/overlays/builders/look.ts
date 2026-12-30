import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetModelChoice } from "../../../generated/PlanetModelChoice";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import type { SystemDetails } from "../../../generated/SystemDetails";
import type { SystemNode } from "../../../generated/SystemNode";
import type { PlanetLook } from "../../../lib/details/picker";
import { classOfStarModel } from "../../../lib/details/planetModel";
import type { StarFacts } from "../../../lib/details/starBody";
import type { Find } from "../../../lib/read";
import { bodyModelKey } from "../../../lib/megastructures/structures";
import {
  drawnFrom,
  planetIconKeys,
  planetLook,
  showsStarModel,
  type BodyLook,
} from "../../../map/system/look";

/** How long a choice rests before its pictures are made, so an arrow key held down asks for one. */
export const REST_MS = 100;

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
 * The small picture of a star of class `planetClass` with the star `model`, or its class's own
 * where that is null: the icon of the class the model is of. A model whose rays the large picture
 * leaves out has none.
 */
export function starThumb(
  planetClass: string,
  model: string | null,
  facts: StarFacts,
): readonly string[] {
  if (model === null) return planetIconKeys(facts.planetClasses.get(planetClass)).large;
  if (!showsStarModel(model, facts)) return [];
  return planetIconKeys(classOfStarModel(model, facts.planetClasses)).large;
}

/** What the large picture of a star leaves out, which only the game shows. */
export type LeftOut = "rays" | "crystals" | "parts";

/**
 * What the large picture of a star of class `planetClass` with `model`, or its class's own where that
 * is null, leaves out, as far as the install says; null for a star shown whole or a model not read
 * yet. A model it lists for no star or planet may have parts of any kind.
 */
export function leftOut(
  planetClass: string,
  model: string | null,
  find: Find<PlanetModelChoice> | null,
  facts: StarFacts,
): LeftOut | null {
  const view = facts.planetClasses.get(planetClass);
  const shown = model ?? view?.star_model;
  if (shown === undefined) return view?.astral_rift === true ? "crystals" : null;
  if (showsStarModel(shown, facts)) return null;
  if (model === null) return "rays";
  if (find === null) return null;
  const listed = find(({ entity }) => entity === model);
  if (listed === undefined) return view?.draws_as_planet === true ? null : "parts";
  return listed.star === true ? "rays" : null;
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

/** `node` with nothing in it but `star`, at its centre, drawn from `model` or its class's own. */
export function aloneWith(
  node: SystemNode,
  details: SystemDetails,
  star: PlanetSummary,
  model: string | null,
): PlacedSystem {
  const placed: PlanetSummary = {
    ...star,
    parent: null,
    layout: star.layout && { ...star.layout, at: [0, 0] },
    entity_name: model ?? undefined,
  };
  return {
    node,
    details: {
      ...details,
      planets: [placed],
      starbase: null,
      other_starbases: [],
      fleets_present: [],
      megastructures: [],
      belts: [],
      wormholes: [],
      orbit_lines: [],
    },
    roll: null,
  };
}

/** The large picture of the landscape whose small one is `art`. */
export function landscapePicture(art: string): PlanetPicture {
  return { key: `${art}:px${LANDSCAPE_PX}`, framed: false, ring: false };
}
