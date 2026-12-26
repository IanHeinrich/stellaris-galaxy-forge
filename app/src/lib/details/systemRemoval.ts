/**
 * Deleting a whole system: the action's name, and the op that deletes one a save held when it
 * was opened.
 */
import type { Op } from "../../generated/Op";
import type { Asking } from "../asking";
import { messageText, msg, type MessageArg, type MessageKey, type MessageRef } from "../i18n";

export const DELETE_SYSTEM: MessageKey = "details.removal.delete_system";

export function deleteSystemOp(system: number): Op {
  return { type: "DeleteSystem", system };
}

/**
 * The confirm question for the description the core gives a delete ("Deleted X and 2 lanes, with
 * ..."), asked in the language shown: the description with its "Deleted" put as "Delete" and what
 * goes called `name`, as its row calls it, since the core has no names of the install's. Null when
 * no `ops.deleted` stands at the head of its chain of edits.
 */
export function deleteQuestion(description: MessageRef, name: string): Asking | null {
  const asked = asDelete(description, name);
  if (asked === null) return null;
  return { title: messageText(msg("ops.delete_question", { what: asked })), text: [] };
}

function asDelete(description: MessageRef, name: string): MessageRef | null {
  if (description.key === "ops.deleted") {
    return msg("ops.delete", { what: called(description.args?.what, name) });
  }
  const edit = description.args?.edit;
  if (typeof edit !== "object" || !("key" in edit)) return null;
  const asked = asDelete(edit, name);
  return asked === null ? null : { ...description, args: { ...description.args, edit: asked } };
}

/** What a description says is deleted, the thing itself first in a list with its lanes. */
function called(what: MessageArg | undefined, name: string): MessageArg {
  if (typeof what !== "object" || !("items" in what)) return name;
  return { ...what, items: [name, ...what.items.slice(1)] };
}
