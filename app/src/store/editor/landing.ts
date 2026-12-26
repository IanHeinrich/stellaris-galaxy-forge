/** What the followers of the stores ask of the edit or history step that is landing. */
import type { EditResult } from "../../generated/EditResult";
import { samePlace, shownPlace, type PagePlace } from "../pages/pagePlace";

/** Where the edit or history step now running was asked from; null between them. */
let askedFrom: PagePlace | null = null;
let replaces = false;

/** Runs `run`, an edit or history step asked for at `place`. */
export async function askedAt<T>(place: PagePlace, run: () => Promise<T>): Promise<T> {
  askedFrom = place;
  try {
    return await run();
  } finally {
    askedFrom = null;
  }
}

/** Whether the edit now landing was asked for on the page on top, with what is selected on it. */
export function askedHere(): boolean {
  return askedFrom !== null && samePlace(askedFrom, shownPlace());
}

/** Notes what the edit now landing did, before any store holds it. */
export function noteLanding({ reclassifies, details_stale }: EditResult): void {
  replaces = reclassifies && details_stale.length > 0;
}

/**
 * Whether the edit now landing puts others in place of a system's bodies, as a new initializer or
 * another roll does. A save system's rename counts as one, and brings nothing.
 */
export function replacesBodies(): boolean {
  return replaces;
}
