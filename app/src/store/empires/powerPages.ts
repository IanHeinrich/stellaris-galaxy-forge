/** The pages of a war and of a federation. */
import type { Entry } from "../inspectorStore";

/** The page war `id` opens. */
export function warEntry(id: number, label: string): Entry {
  return { ref: { kind: "war", id }, label };
}

/** The page federation `id` opens. */
export function federationEntry(id: number, label: string): Entry {
  return { ref: { kind: "federation", id }, label };
}
