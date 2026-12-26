import type { KeyboardEvent } from "react";

/** The keys the panels act on, named once so no handler spells a literal. */
export const ENTER = "Enter";
export const ESCAPE = "Escape";
export const SPACE = " ";

/** Stops a key held since before the dialog opened from pressing the button that takes focus. */
export function dropRepeat(e: Pick<KeyboardEvent, "key" | "repeat" | "preventDefault">) {
  if (e.repeat && (e.key === ENTER || e.key === SPACE)) e.preventDefault();
}

/** Drops the repeats of a key held now, until it is let go or another is pressed. */
export function dropHeldKey(): void {
  const done = () => {
    document.removeEventListener("keydown", onDown, { capture: true });
    document.removeEventListener("keyup", done, { capture: true });
  };
  const onDown = (e: globalThis.KeyboardEvent) => {
    if (e.repeat) dropRepeat(e);
    else done();
  };
  document.addEventListener("keydown", onDown, { capture: true });
  document.addEventListener("keyup", done, { capture: true });
}
