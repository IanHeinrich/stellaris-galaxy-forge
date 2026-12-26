import { DRAG_HINTS } from "../../../lib/details/orbitIntent";
import type { Pt } from "../../../lib/geometry/pt";
import { ambientObjectName } from "../../../lib/megastructures/ambientObjectAdd";
import {
  ambientObjectPoint,
  ambientObjectsOf,
  mainStarPoint,
  placedAmbientObject,
} from "../../../lib/megastructures/ambientObjects";
import { editableId } from "../../../lib/megastructures/placedRows";
import { ambientObjectEntry } from "../../../store/inspectorStore";
import type { SystemContext } from "../context";
import { grabOf, NO_MARKS } from "../drag";
import { FreeDrag } from "../freeDrag";
import {
  artOf,
  AT_ITS_POINT,
  FREE,
  NO_STRUCTURE_CHANCE,
  NOTHING,
  opensPage,
  placedTip,
  PLAIN_ICON,
  plateOf,
  structureIn,
  type SceneStructure,
  type StructureKindRow,
  type StructureScene,
} from "./structure";

/**
 * The fewest screen pixels across an ambient object's model is drawn: a derelict ship's model is a
 * ship's size, a speck beside its plate at the zoom a system opens at, where a megastructure's fills it.
 */
export const AMBIENT_OBJECT_MIN_PX = 36;

/**
 * Each ambient object the system's own block places at a point, drawn by its model where it has
 * one and as a plain mark where not. What the initializer places, at random or at a body, is left
 * undrawn: the game picks its spot.
 */
function ambientObjects({ src, base, editing, movedObjects }: StructureScene): SceneStructure[] {
  const objects = ambientObjectsOf(src.details);
  if (objects.length === 0) return NOTHING;
  const star = mainStarPoint(base, src.details);
  return objects.flatMap((object) => {
    if (object.origin.from !== "effect") return [];
    const id = object.origin.id;
    const at = movedObjects?.get(id) ?? ambientObjectPoint(object, star);
    if (at === null) return [];
    const view = src.ambientObjectTypes.get(object.kind);
    const art = artOf(object, {
      modelKey: view?.portrait ?? null,
      iconKeys: NOTHING,
      ...PLAIN_ICON,
      chance: NO_STRUCTURE_CHANCE,
    });
    const plate = plateOf(object, {
      name: ambientObjectName(object.kind, view),
      named: true,
      on: null,
      resources: NOTHING,
    });
    return [
      {
        kind: "ambient_object",
        id,
        x: at.x,
        y: at.y,
        scale: 1,
        ...art,
        ...plate,
        art,
        plate,
        level: null,
        move: editing.ambientObjects.has(id) ? FREE : null,
        minPx: AMBIENT_OBJECT_MIN_PX,
        ...AT_ITS_POINT,
      },
    ];
  });
}

/**
 * The drag of ambient object `id`, pressed at `from`, or null when it may not move: about the
 * system's main star, as the game places it.
 */
function ambientObjectDrag(
  frame: Pick<SystemContext, "id" | "structures" | "layout" | "details">,
  id: number,
  from: Pt,
): FreeDrag | null {
  const system = frame.id;
  const shown = structureIn(frame, "ambient_object", id);
  if (system === null || shown?.move?.place !== "free") return null;
  return new FreeDrag({
    at: shown,
    grab: grabOf(shown, from),
    centre: mainStarPoint(frame.layout, frame.details),
    marks: NO_MARKS,
    hint: DRAG_HINTS.ambientObject,
    intent: ({ point }) => ({ kind: "moveAmbientObject", system, ambientObject: id, ...point }),
  });
}

export const AMBIENT_OBJECT: StructureKindRow = {
  build: ambientObjects,
  tip: placedTip,
  open: opensPage(ambientObjectEntry),
  pageNeeds: (ctx, id) => {
    const object = placedAmbientObject(ctx.details, id);
    return object !== undefined && editableId(object.origin) !== null ? "ambient_objects" : null;
  },
  menu: () => null,
  drag: ambientObjectDrag,
  plateTips: false,
};
