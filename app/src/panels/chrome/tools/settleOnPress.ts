import type { RefObject } from "react";

/** What a press can set going: a window's or a tool's main button. */
const ACTIONS = 'button.primary, button[type="submit"]';

/** The number being typed, and what settles it: false for a number its field can't take. */
interface Typing {
  input: RefObject<HTMLElement | null>;
  settle(): boolean;
}

let typing: Typing | null = null;
/** Whether the last press was made on a number its field couldn't take. */
let refused = false;
/** Whether what that press sets going is stopped, through the presses of one double click. */
let stopped = false;

/** The map acts on this, before any mousedown. */
function onPointerDown(e: PointerEvent): void {
  const elsewhere = typing !== null && !typing.input.current?.contains(e.target as Node);
  refused = elsewhere && typing?.settle() === false;
}

/** Only this counts the presses of a double click, whose second belongs to the first. */
function onMouseDown(e: MouseEvent): void {
  stopped = refused || (stopped && e.detail > 1);
}

function onAction(e: MouseEvent): void {
  // A click of no presses came from the keyboard.
  if (!stopped || e.detail === 0) return;
  if (e.type === "click" && (e.target as Element).closest(ACTIONS) === null) return;
  e.preventDefault();
  e.stopPropagation();
}

/**
 * Settles the number typed into `input` as soon as the pointer is pressed anywhere else, before
 * that press does anything: a row that keeps the focus where it is would otherwise act on the
 * number from before. When `settle` can't take the number, the press's own button or double click
 * does nothing, so the player sees why; a press on the map still draws, with the last number
 * taken. Returns what ends the watch.
 */
export function settleOnPress(
  input: RefObject<HTMLElement | null>,
  settle: () => boolean,
): () => void {
  const mine: Typing = { input, settle };
  typing = mine;
  document.addEventListener("pointerdown", onPointerDown, { capture: true });
  document.addEventListener("mousedown", onMouseDown, { capture: true });
  document.addEventListener("click", onAction, { capture: true });
  document.addEventListener("dblclick", onAction, { capture: true });
  return () => {
    if (typing === mine) typing = null;
  };
}
