let edits: Promise<unknown> = Promise.resolve();

/** Runs edits one at a time, so their results apply in the order they were asked for. */
export function enqueue<T>(run: () => Promise<T>): Promise<T> {
  const next = edits.then(run, run);
  edits = next.catch(() => undefined);
  return next;
}

/** Resolves once every edit asked for has been answered and applied, those asked for meanwhile included. */
export async function editsSettled(): Promise<void> {
  let last: Promise<unknown>;
  do {
    last = edits;
    await last;
  } while (last !== edits);
}
