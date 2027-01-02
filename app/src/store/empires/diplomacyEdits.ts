/** The edits an empire's diplomacy window makes. */
import { applyOp } from "../editor/editorEdits";

export function endTruce(country: number, other: number): Promise<boolean> {
  return applyOp({ type: "RemoveTruce", country, other });
}

/** Gives `subject` to `overlord`, or frees it for null. */
export function setOverlord(subject: number, overlord: number | null): Promise<boolean> {
  return applyOp({ type: "SetOverlord", subject, overlord });
}
