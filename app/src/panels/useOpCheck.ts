import type { Op } from "../generated/Op";
import { opCheckKey, useOpCheckStore } from "../store/opCheckStore";

/**
 * Why `op`, about a body of `system`, would be refused: a reason, null when it would apply,
 * or undefined until the core has answered, and for no op, which asks nothing. It is asked
 * again once an edit, undo or redo stales that system's details, or with no system after any
 * edit, undo or redo. It asks from the render rather than an effect, so a menu drawn once still
 * asks.
 */
export function useOpCheck(op: Op | null, system: number | null): string | null | undefined {
  const key = op === null ? null : opCheckKey(op, system);
  const generation = useOpCheckStore((s) =>
    system === null ? s.edits : (s.generations.get(system) ?? 0),
  );
  const check = useOpCheckStore((s) => (key === null ? undefined : s.answers.get(key)));
  if (op === null) return undefined;
  if (check?.generation === generation) return check.refusal;
  useOpCheckStore.getState().ask(op, system, generation);
  return undefined;
}
