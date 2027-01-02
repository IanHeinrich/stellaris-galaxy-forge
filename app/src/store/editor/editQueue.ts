import { isEditableTarget } from "../../lib/keys";
import { returnFocus } from "../app/focusReturning";

/**
 * The one place that knows which edits were asked for and have not landed. Saving and leaving ask
 * it, so an edit is queued in the step that asks for it, and what it must read first is read in
 * its turn.
 */
let edits: Promise<unknown> = Promise.resolve();
let waiting = 0;
/** The edits agreed to that are not in the queue yet. */
const agreed = new Set<Promise<void>>();

/** Runs edits one at a time, so their results apply in the order they were asked for. */
export function enqueue<T>(run: () => Promise<T>): Promise<T> {
  waiting++;
  const next = edits.then(run, run);
  edits = next.then(
    () => void waiting--,
    () => void waiting--,
  );
  return next;
}

/** Whether an edit asked for has yet to be answered and applied. */
export function editsWaiting(): boolean {
  return waiting > 0 || agreed.size > 0;
}

/** Resolves once every edit asked for has been answered and applied, those asked for meanwhile included. */
export async function editsSettled(): Promise<void> {
  while (editsWaiting()) await Promise.all([edits, ...agreed]);
}

/**
 * Makes the edit the player has just agreed to with `send`, which queues it at once, when `still`
 * says it may be made after the edits asked for before the answer have landed. It counts as asked
 * for from the answer on, though it is in the queue only then. Null when it may not be made.
 */
export async function sendAgreed<T>(
  still: () => boolean,
  send: () => Promise<T>,
): Promise<T | null> {
  let queued = () => undefined as void;
  const held = new Promise<void>((resolve) => (queued = resolve));
  agreed.add(held);
  try {
    while (waiting > 0) await edits;
    return still() ? send() : null;
  } finally {
    agreed.delete(held);
    queued();
  }
}

/** Whether `field` makes its edit once it loses the focus, as a slider does too. */
function editsOnBlur(field: HTMLElement): boolean {
  return isEditableTarget(field) || (field as Partial<HTMLInputElement>).type === "range";
}

/**
 * Asks for the edit a field with the caret makes once it loses it. One in a dialog is the
 * dialog's own, and gives the document nothing until its button is pressed.
 */
export function commitTyped(): void {
  if (typeof document === "undefined") return;
  const field = document.activeElement as HTMLElement | null | undefined;
  if (field == null || !editsOnBlur(field) || field.closest('[role="dialog"]')) return;
  field.blur();
  if (field.isConnected) returnFocus(field, { preventScroll: true });
}
