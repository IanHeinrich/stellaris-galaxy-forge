import type { KeyboardEvent } from "react";
import { listStep } from "../../gridKeys";

/** Left and Right move along a row of choices as Up and Down do. */
const ALONG: Readonly<Record<string, string | undefined>> = {
  ArrowRight: "ArrowDown",
  ArrowLeft: "ArrowUp",
};

/**
 * Where a press moves the choice at `at` in a row of `count`: any arrow a step, wrapping round,
 * and Home and End to either end. Null for any other key, and for one held with a modifier, which
 * is a shortcut of the map's.
 */
export function radioStep(
  e: Pick<KeyboardEvent, "key" | "shiftKey" | "ctrlKey" | "altKey" | "metaKey">,
  at: number,
  count: number,
): number | null {
  if (e.shiftKey || e.ctrlKey || e.altKey || e.metaKey) return null;
  const key = ALONG[e.key] ?? e.key;
  // With nothing chosen, Up starts from the first so it wraps to the last.
  return listStep(key, at < 0 && key === "ArrowUp" ? 0 : at, count, { wrap: true });
}
