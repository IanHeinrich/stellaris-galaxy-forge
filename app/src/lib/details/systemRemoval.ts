/**
 * Deleting a whole system: the action's name, and the op that deletes one a save held when it
 * was opened.
 */
import type { Op } from "../../generated/Op";
import type { Asking } from "../asking";
import { messageText, msg, type MessageKey, type MessageRef } from "../i18n";

export const DELETE_SYSTEM: MessageKey = "details.removal.delete_system";

export function deleteSystemOp(system: number): Op {
  return { type: "DeleteSystem", system };
}

/**
 * The confirm question for the description the core gives a delete ("Deleted X and 2 lanes, with
 * ..."), asked in the language shown: the description with its "Deleted" put as "Delete", or null
 * when no `ops.deleted` stands at the head of its chain of edits.
 */
export function deleteQuestion(description: MessageRef): Asking | null {
  const asked = asDelete(description);
  if (asked === null) return null;
  return { title: messageText(msg("ops.delete_question", { what: asked })), text: [] };
}

function asDelete(description: MessageRef): MessageRef | null {
  if (description.key === "ops.deleted") return msg("ops.delete", description.args);
  const edit = description.args?.edit;
  if (typeof edit !== "object" || !("key" in edit)) return null;
  const asked = asDelete(edit);
  return asked === null ? null : { ...description, args: { ...description.args, edit: asked } };
}
