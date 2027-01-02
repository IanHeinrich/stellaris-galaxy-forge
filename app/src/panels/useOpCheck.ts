import type { Op } from "../generated/Op";
import { useT } from "../store/app/languageStore";
import { opCheckKey, useOpCheckStore, type OpCheckState } from "../store/app/opCheckStore";
import { messageText } from "../lib/i18n";

/**
 * Why `op`, about a body of `system`, would be refused: a reason in the language shown, null when it would apply,
 * or undefined until the core has answered, and for no op, which asks nothing. It is asked
 * again once an edit, undo or redo stales that system's details, or with no system after any
 * edit, undo or redo. It asks from the render rather than an effect, so a menu drawn once still
 * asks. Of a batch, which the core checks no further than its ops, it is the first refusal of them.
 */
export function useOpCheck(op: Op | null, system: number | null): string | null | undefined {
  useT();
  const ops = op === null ? [] : op.type === "Batch" ? op.ops : [op];
  const generation = useOpCheckStore((s) =>
    system === null ? s.edits : (s.generations.get(system) ?? 0),
  );
  const answer = ({ answers }: OpCheckState, one: Op) => {
    const check = answers.get(opCheckKey(one, system));
    return check?.generation === generation ? check.refusal : undefined;
  };
  const refusal = useOpCheckStore((s) => {
    const all = ops.map((one) => answer(s, one));
    return all.find((given) => given != null) ?? (all.includes(undefined) ? undefined : null);
  });
  if (op === null) return undefined;
  const store = useOpCheckStore.getState();
  for (const one of ops) {
    if (answer(store, one) === undefined) store.ask(one, system, generation);
  }
  return refusal == null ? refusal : messageText(refusal);
}
