import { useKnownProblem } from "../../useKnownProblem";
import { useDeletion, type DeletionTarget } from "./useDeletion";

/** The page's button that deletes `target` (its whole ring world where it belongs to one), disabled with the core's reason while it refuses. */
export function RemovalAction({ target }: { target: DeletionTarget }) {
  const { label, refusal, op, run } = useDeletion(target);
  const { warning } = useKnownProblem(op.type, op);
  return (
    <div className="pl-remove">
      <button
        type="button"
        className="pl-remove-button"
        disabled={refusal !== null}
        title={refusal ?? warning}
        onClick={() => void run()}
      >
        {label}
      </button>
      {refusal && <span className="muted">{refusal}</span>}
      {refusal === null && warning !== undefined && <span className="warn">{warning}</span>}
    </div>
  );
}
