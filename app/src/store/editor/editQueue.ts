import { isEditableTarget } from "../../lib/keys";

let edits: Promise<unknown> = Promise.resolve();
let waiting = 0;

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
  return waiting > 0;
}

/** Resolves once every edit asked for has been answered and applied, those asked for meanwhile included. */
export async function editsSettled(): Promise<void> {
  while (editsWaiting()) await edits;
}

/**
 * Asks for the edit a field with the caret makes once it loses it. One in a dialog is the
 * dialog's own, and gives the document nothing until its button is pressed.
 */
export function commitTyped(): void {
  if (typeof document === "undefined") return;
  const field = document.activeElement as HTMLElement | null | undefined;
  if (field == null || !isEditableTarget(field) || field.closest('[role="dialog"]')) return;
  field.blur();
  if (field.isConnected) field.focus({ preventScroll: true });
}
