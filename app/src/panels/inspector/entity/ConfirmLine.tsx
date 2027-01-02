import { useLayoutEffect, useRef, type RefObject } from "react";
import { useT } from "../../../store/app/languageStore";
import { focusBack, openerNow } from "../../dialogs/focusBack";
import { around, focusLeft } from "../../focusLeft";

/**
 * Hands the focus back as `line` goes once it is answered: to the control that asked, where it is
 * still there, else to what is left around the line. Returns what an answer calls first.
 */
function useFocusReturned(line: RefObject<HTMLElement | null>): () => void {
  const answered = useRef(false);
  useLayoutEffect(() => {
    const asked = openerNow();
    const places = line.current === null ? [] : around(line.current);
    return () => {
      if (!answered.current) return;
      queueMicrotask(() => {
        if (document.activeElement === document.body) focusBack(asked);
        focusLeft(places);
      });
    };
  }, [line]);
  return () => {
    answered.current = true;
  };
}

/**
 * An edit waiting on the user: what the game will take away for it, and the buttons that make it or
 * drop it. Its edge says whether it warns or only asks.
 */
export function ConfirmLine({
  tone = "warn",
  className = "",
  warnings,
  confirmLabel,
  confirmDisabledReason,
  onConfirm,
  onCancel,
}: {
  tone?: "warn" | "accent";
  className?: string;
  warnings: readonly string[];
  confirmLabel: string;
  /** Why the confirm button can't be clicked yet; unset, it can. */
  confirmDisabledReason?: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const t = useT();
  const line = useRef<HTMLDivElement>(null);
  const answered = useFocusReturned(line);
  const answer = (run: () => void) => () => {
    answered();
    run();
  };
  return (
    <div ref={line} className={`confirm-line ${tone} ${className}`.trimEnd()} role="alert">
      {warnings.map((warning) => (
        <span key={warning}>{warning}</span>
      ))}
      <span className="confirm-line-actions">
        <button
          type="button"
          className="dp-amount"
          disabled={confirmDisabledReason !== undefined}
          title={confirmDisabledReason}
          onClick={answer(onConfirm)}
        >
          {confirmLabel}
        </button>
        <button type="button" className="dp-amount" onClick={answer(onCancel)}>
          {t("entity.common.cancel")}
        </button>
      </span>
    </div>
  );
}
