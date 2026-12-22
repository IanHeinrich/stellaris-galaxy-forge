import { useDeletion, type DeletionTarget } from "../../inspector/entity/useDeletion";
import { RefusableMenuItem } from "./MenuItem";

/** Deletes `target` (its whole ring world where it belongs to one), or says why it cannot: offered once the core has answered. */
export function DeleteItem({ target, className }: { target: DeletionTarget; className?: string }) {
  const { label, refusal, op, run } = useDeletion(target);
  return (
    <RefusableMenuItem refusal={refusal} sends={op.type} op={op} run={run} className={className}>
      {label}
    </RefusableMenuItem>
  );
}
