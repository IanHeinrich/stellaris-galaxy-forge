/**
 * The op that deletes a save's megastructure, the row facts its confirm reads, and the sentence
 * the confirm asks; and the op and sentence that take a scenario's ruin out.
 */
import { NULL_ID } from "../../generated/constants";
import type { EntityNode } from "../../generated/EntityNode";
import type { EntityView } from "../../generated/EntityView";
import type { MegastructureDismantle } from "../../generated/MegastructureDismantle";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { Op } from "../../generated/Op";
import type { RowOrigin } from "../../generated/RowOrigin";
import type { Asking } from "../asking";
import { t, type MessageKey } from "../i18n";
import { listing } from "../details/listing";

export const DELETE_MEGASTRUCTURE: MessageKey = "details.removal.delete_megastructure";

export function deleteMegastructureOp(megastructure: number): Op {
  return { type: "DeleteMegastructure", megastructure };
}

/** The op that takes ruin `megastructure` out of its scenario system's block. */
export function removeRuinOp(megastructure: number): Op {
  return { type: "RemoveMegastructure", megastructure };
}

/**
 * The question before deleting the megastructure named `name`, in the system named `system`, or in
 * no system read so far; `goes` says what the deletion takes.
 */
function deleteAsking(name: string, system: string | null, goes: MessageKey): Asking {
  const title =
    system === null
      ? t("details.removal.ask.delete", { what: name })
      : t("details.removal.ask.delete_in", { name, system });
  return { title, text: [t(goes)] };
}

/**
 * The question before taking what the scenario's own block places, named `name`, out of the system
 * named `system`, or of no system read so far: a ruin or an ambient object.
 */
export function removePlacedQuestion(name: string, system: string | null): Asking {
  return deleteAsking(name, system, "details.removal.goes.from_scenario");
}

/**
 * The rows of a scenario system, from `origins`, that taking out row `id` takes or renumbers: it
 * and every later one of its kind, since a ruin's or an ambient object's id is its place in the
 * system's block.
 */
export function placedFrom(origins: readonly (RowOrigin | undefined)[], id: number): number[] {
  const later = origins.flatMap((origin) =>
    origin?.from === "effect" && origin.id > id ? [origin.id] : [],
  );
  return [id, ...later];
}

/** The system of `details` that lists megastructure `id`, or null where none read so far does. */
export function systemOfMegastructure(
  details: ReadonlyMap<number, Pick<SystemDetails, "megastructures">>,
  id: number,
): number | null {
  return listing(details, "megastructures", id)?.system ?? null;
}

/** What a megastructure row says of itself that its deletion takes along. */
export interface MegastructureRow {
  kind: string;
  /** Whether it has a bypass: a hyper relay's link or a gateway's. */
  bypass: boolean;
}

/** The id a row's `key` names, or null when the key is absent or names nothing. */
function reference(nodes: readonly EntityNode[], key: string): number | null {
  const node = nodes.find((n) => n.key === key);
  if (node?.value.kind !== "scalar") return null;
  const id = Number(node.value.text);
  return Number.isInteger(id) && id !== NULL_ID ? id : null;
}

/** A megastructure row's facts, from the top level of its entity. */
export function megastructureRow(nodes: readonly EntityNode[]): MegastructureRow {
  const type = nodes.find((n) => n.key === "type");
  return {
    kind: type?.value.kind === "scalar" ? type.value.text : "",
    bypass: reference(nodes, "bypass") !== null,
  };
}

/** Whether an entity was added since the file was opened: its statement has no bytes in the file. */
export function addedThisSession(view: EntityView): boolean {
  return view.span[0] === view.span[1];
}

/** What a deletion takes besides the row: read before the confirm asks. */
export interface MegastructureLoss {
  row: MegastructureRow;
  /** The row was added since the file was opened, so its removal takes back what its add wrote. */
  added: boolean;
  /** What the game data says its dismantle takes back; null without game data. */
  dismantle: MegastructureDismantle | null;
}

/** A type whose dismantle takes nothing back. */
export const EMPTY_DISMANTLE: MegastructureDismantle = {
  modifiers: [],
  deposits: [],
  variables: [],
};

/**
 * The question before deleting the megastructure named `name` in the system named `system`, or in
 * no system read so far.
 */
export function deleteMegastructureQuestion(
  name: string,
  system: string | null,
  { dismantle, added }: MegastructureLoss,
): Asking {
  const kept = dismantle === null && !added;
  return deleteAsking(
    name,
    system,
    kept ? "details.removal.goes.from_save_kept" : "details.removal.goes.from_save",
  );
}
