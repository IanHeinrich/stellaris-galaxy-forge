import type { ReactNode } from "react";
import type { Op } from "../../../generated/Op";
import type { Sends } from "../../../lib/knownProblems";
import { useT } from "../../../store/languageStore";
import { EditButton } from "../../EditControls";

/** The button that takes a row's thing off its body. */
export interface RemoveAction {
  sends: Sends;
  /** The op itself, where the row knows it. */
  op?: Op;
  title: string;
  label: string;
  run: () => void;
  /** It can't be taken off now; `title` says why. */
  disabled?: boolean;
  /** The id of what describes the row, while it shows. */
  describedBy?: string;
}

/** A row's ✕ button, which runs `remove`. */
export function RemoveButton({ remove, className }: { remove: RemoveAction; className: string }) {
  return (
    <EditButton
      sends={remove.sends}
      op={remove.op}
      className={className}
      title={remove.title}
      aria-label={remove.label}
      aria-describedby={remove.describedBy}
      disabled={remove.disabled}
      onClick={remove.run}
    >
      ✕
    </EditButton>
  );
}

/**
 * Who of several selected bodies has a row, and the buttons that act on it; drawn under the row's
 * other lines.
 */
export interface Spread {
  line: string;
  actions: ReactNode;
}

/** A spread row's line saying who has it, and its buttons under it. */
export function SpreadLines({ spread }: { spread: Spread | undefined }) {
  if (spread === undefined) return null;
  return (
    <>
      <span className="l3">{spread.line}</span>
      <span className="pl-spread-acts">{spread.actions}</span>
    </>
  );
}

/**
 * A spread row's buttons: Add to the `lacking` bodies without it, where any lack it, and Remove
 * from the `holders` that have it.
 */
export function SpreadActions({
  lacking,
  holders,
  adds,
  removes,
  addTitle,
  removeTitle,
  onAdd,
  onRemove,
}: {
  lacking: number;
  holders: number;
  /** The op each button sends. */
  adds: Sends;
  removes: Sends;
  addTitle: string;
  removeTitle: string;
  onAdd: () => void;
  onRemove: () => void;
}) {
  const t = useT();
  return (
    <>
      {lacking > 0 && (
        <EditButton sends={adds} className="dp-amount" title={addTitle} onClick={onAdd}>
          {t("entity.spread.add_to_others", { count: lacking })}
        </EditButton>
      )}
      <EditButton sends={removes} className="dp-amount" title={removeTitle} onClick={onRemove}>
        {t("entity.spread.remove_from", { count: holders })}
      </EditButton>
    </>
  );
}
