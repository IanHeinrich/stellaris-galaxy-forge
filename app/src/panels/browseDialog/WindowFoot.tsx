import type { ReactNode } from "react";
import { useT } from "../../store/app/languageStore";

/**
 * The foot of a window that does one thing with what is chosen in it: `note` on the left, then
 * Cancel and the action, with `blocked`, why it is off, as its title.
 */
export function WindowFoot({
  note,
  noteClassName = "muted",
  action,
  disabled,
  blocked,
  onCancel,
  onAct,
}: {
  note?: ReactNode;
  noteClassName?: string;
  /** The words of the button that acts. */
  action: string;
  disabled: boolean;
  blocked?: string | null;
  onCancel: () => void;
  /** Left out in a form, whose submit the button is. */
  onAct?: () => void;
}) {
  const t = useT();
  return (
    <>
      <span className={`browse-note ${noteClassName}`}>{note}</span>
      <button type="button" onClick={onCancel}>
        {t("entity.common.cancel")}
      </button>
      <button
        type={onAct === undefined ? "submit" : "button"}
        className="primary"
        disabled={disabled}
        title={blocked ?? undefined}
        onClick={onAct}
      >
        {action}
      </button>
    </>
  );
}
