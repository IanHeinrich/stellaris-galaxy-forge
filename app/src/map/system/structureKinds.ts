import type { CapabilityFlag } from "../../lib/capabilities";
import { placedAmbientObject } from "../../lib/megastructures/ambientObjects";
import { editableId, megastructurePageNeeds, originOf } from "../../lib/megastructures/placedRows";
import { capabilityFor } from "../../lib/entities";
import type { Pt } from "../../lib/geometry/pt";
import {
  ambientObjectEntry,
  type Entry,
  fleetEntry,
  useInspectorStore,
} from "../../store/inspectorStore";
import type { ContextTarget } from "../../store/mapChromeStore";
import type { Drag } from "./drag";
import type { SystemContext } from "./context";
import { AmbientObjectDrag, FleetDrag, MegastructureDrag } from "./drags";
import type { SceneTarget } from "./picking";
import type { StructureKind } from "./structures";

/** What the scene does with a megastructure, a starbase, an ambient object, a fleet or several. */
interface StructureKindRow {
  /** Opens the Inspector page a click asks for, named `label`. */
  open(ctx: SystemContext, system: number, id: number, label: string): void;
  /**
   * What the open document must support for the page of structure `id`, as the scene `ctx` shows
   * it; null where the structure has no page.
   */
  pageNeeds(ctx: SystemContext, id: number): CapabilityFlag | undefined | null;
  /** The menu a right-click opens; null for the system space's. */
  menu(system: number, id: number): ContextTarget | null;
  /** The drag a press starts, from the scene `frame`; null where it may not move. */
  drag(frame: SystemContext, id: number, from: Pt): Drag | null;
  /** Its plate's resource icons show tooltips. */
  tips: boolean;
}

/** Opens the page `entry` makes. */
function opensPage(
  entry: (system: number, id: number, label: string) => Entry,
): StructureKindRow["open"] {
  return (_ctx, system, id, label) =>
    useInspectorStore.getState().openFromMap(entry(system, id, label));
}

/** Opens the system's page at the list the fleets of count `id` are in, the military one first. */
function openFleetList(ctx: SystemContext, _system: number, id: number): void {
  const group = ctx.structures.find((s) => s.kind === "fleet_group" && s.id === id);
  const military = ctx.details?.fleets_present.some(
    (f) => f.military && group?.members?.includes(f.id),
  );
  useInspectorStore.getState().showSystemSection(military ? "system.military" : "system.utility");
}

export const STRUCTURE_KINDS: Readonly<Record<StructureKind, StructureKindRow>> = {
  megastructure: {
    open: opensPage((_system, id, label) => ({ ref: { kind: "megastructure", id }, label })),
    pageNeeds: (ctx, id) => {
      const row = ctx.details?.megastructures.find((m) => m.id === id);
      return megastructurePageNeeds(row === undefined ? undefined : originOf(row));
    },
    menu: (system, id) => ({ kind: "megastructure", system, id }),
    drag: (frame, id, from) => MegastructureDrag.start(frame, id, from),
    tips: true,
  },
  starbase: {
    open: opensPage((system, id, label) => ({ ref: { kind: "starbase", system, id }, label })),
    pageNeeds: () => capabilityFor("starbase"),
    menu: () => null,
    drag: () => null,
    tips: false,
  },
  ambient_object: {
    open: opensPage(ambientObjectEntry),
    pageNeeds: (ctx, id) => {
      const object = placedAmbientObject(ctx.details, id);
      return object !== undefined && editableId(object.origin) !== null ? "ambient_objects" : null;
    },
    menu: () => null,
    drag: (frame, id, from) => AmbientObjectDrag.start(frame, id, from),
    tips: false,
  },
  fleet: {
    open: opensPage((_system, id, label) => fleetEntry(id, label)),
    pageNeeds: () => capabilityFor("fleet"),
    menu: (system, id) => ({ kind: "fleet", system, id }),
    drag: (frame, id) => FleetDrag.start(frame, id),
    tips: false,
  },
  fleet_group: {
    open: openFleetList,
    pageNeeds: () => capabilityFor("fleet"),
    menu: () => null,
    drag: () => null,
    tips: false,
  },
};

/** Whether `target` names a structure. */
export function isStructure(
  target: SceneTarget | null,
): target is { readonly kind: StructureKind; readonly id: number } {
  return target !== null && Object.prototype.hasOwnProperty.call(STRUCTURE_KINDS, target.kind);
}
