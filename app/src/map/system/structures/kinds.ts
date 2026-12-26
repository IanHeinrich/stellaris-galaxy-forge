import type { SceneTarget } from "../picking";
import { AMBIENT_OBJECT } from "./ambientObject";
import { FLEET, FLEET_GROUP } from "./fleet";
import { MEGASTRUCTURE } from "./megastructure";
import { STARBASE } from "./starbase";
import type { SceneStructure, StructureKind, StructureKindRow, StructureScene } from "./structure";

/** Each kind of structure, in the order they are drawn: the fleets on top. */
export const STRUCTURE_KINDS: Readonly<Record<StructureKind, StructureKindRow>> = {
  megastructure: MEGASTRUCTURE,
  starbase: STARBASE,
  ambient_object: AMBIENT_OBJECT,
  fleet: FLEET,
  fleet_group: FLEET_GROUP,
};

/** Every structure of the system, the first drawn lowest. */
export function sceneStructures(scene: StructureScene): SceneStructure[] {
  return Object.values(STRUCTURE_KINDS).flatMap((kind) => kind.build(scene));
}

/** Whether `target` names a structure. */
export function isStructure(
  target: SceneTarget | null,
): target is { readonly kind: StructureKind; readonly id: number } {
  return target !== null && Object.prototype.hasOwnProperty.call(STRUCTURE_KINDS, target.kind);
}
