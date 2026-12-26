import { useT } from "../../../store/app/languageStore";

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
  return (
    <div className={`confirm-line ${tone} ${className}`.trimEnd()} role="alert">
      {warnings.map((warning) => (
        <span key={warning}>{warning}</span>
      ))}
      <span className="confirm-line-actions">
        <button
          type="button"
          className="dp-amount"
          disabled={confirmDisabledReason !== undefined}
          title={confirmDisabledReason}
          onClick={onConfirm}
        >
          {confirmLabel}
        </button>
        <button type="button" className="dp-amount" onClick={onCancel}>
          {t("entity.common.cancel")}
        </button>
      </span>
    </div>
  );
}
