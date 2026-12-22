import type { KeyboardEvent } from "react";

/** The keys the panels act on, named once so no handler spells a literal. */
export const ENTER = "Enter";
export const ESCAPE = "Escape";
export const SPACE = " ";

/** Stops a key held since before the dialog opened from pressing the button that takes focus. */
export function dropRepeat(e: KeyboardEvent) {
  if (e.repeat && (e.key === ENTER || e.key === SPACE)) e.preventDefault();
}
