import { errorText } from "../api/appErrors";
import { logAppError } from "../api/invoke";

let failed: ((error: unknown) => void) | null = null;

/** Has `handler` told of every failure `guarded` meets, until the function returned is called. */
export function onMapFailure(handler: (error: unknown) => void): () => void {
  failed = handler;
  return () => {
    if (failed === handler) failed = null;
  };
}

/**
 * Runs `work`, what a store's change does to the map. A failure goes to the map's host, not to
 * whatever changed the store, which has nothing to do with the map. Without a host it is thrown.
 */
export function guarded(work: () => void): void {
  try {
    work();
  } catch (error) {
    if (failed === null) throw error;
    failed(error);
  }
}

/** Runs every one of `steps`, which let go of what the map holds; one that fails is logged and stops no other. */
export function runEach(steps: Iterable<() => void>): void {
  for (const step of steps) {
    try {
      step();
    } catch (error) {
      logAppError(errorText(error));
    }
  }
}
