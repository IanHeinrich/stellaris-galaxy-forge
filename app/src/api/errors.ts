import type { SgfError } from "../generated/SgfError";
import { messageText, msg, type MessageRef } from "../lib/i18n";

/** True when `e` is a command failure from the Rust side. */
export function isSgfError(e: unknown): e is SgfError {
  return (
    typeof e === "object" &&
    e !== null &&
    "kind" in e &&
    "message" in e &&
    typeof e.message === "object" &&
    e.message !== null
  );
}

/** What a rejection says, to show in the language then shown: an `SgfError`'s message, an `Error`'s, else the value itself. */
export function errorRef(e: unknown): MessageRef {
  if (isSgfError(e)) return e.message;
  return msg("core.text", { text: e instanceof Error ? e.message : String(e) });
}

/** The text of a rejection, in the language shown. */
export function errorMessage(e: unknown): string {
  return messageText(errorRef(e));
}
