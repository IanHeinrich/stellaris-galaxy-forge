import { useT } from "../../../store/app/languageStore";

/** What the game will take away for an edit waiting on the user, and the buttons that make it or drop it. */
export function ConfirmLine({
  className,
  warnings,
  confirmLabel,
  confirmDisabledReason,
  onConfirm,
  onCancel,
}: {
  className: string;
  warnings: readonly string[];
  confirmLabel: string;
  /** Why the confirm button can't be clicked yet; unset, it can. */
  confirmDisabledReason?: string;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const t = useT();
  return (
    <div className={className} role="alert">
      {warnings.map((warning) => (
        <span key={warning}>{warning}</span>
      ))}
      <span className="pl-dep-confirm-actions">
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
