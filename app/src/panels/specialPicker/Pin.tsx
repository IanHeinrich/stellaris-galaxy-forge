import { useT } from "../../store/app/languageStore";
import "./specialPicker.css";

/** The star at the end of a row that pins what the row is of, or unpins it. */
export function PinStar({
  name,
  pinned,
  onToggle,
}: {
  name: string;
  pinned: boolean;
  onToggle(): void;
}) {
  const t = useT();
  return (
    <button
      type="button"
      tabIndex={-1}
      className={`link pin-star${pinned ? " on" : ""}`}
      aria-label={t(pinned ? "fields.initializers.unpin_named" : "fields.initializers.pin_named", {
        name,
      })}
      title={t(pinned ? "fields.initializers.unpin_titled" : "fields.initializers.pin_titled")}
      onMouseDown={(e) => e.stopPropagation()}
      onClick={onToggle}
    >
      {pinned ? "★" : "☆"}
    </button>
  );
}

/** The button at a browser's foot that pins the highlighted row, null where it can't be pinned. */
export function PinButton({
  pinned,
  onToggle,
}: {
  pinned: boolean;
  onToggle: (() => void) | null;
}) {
  const t = useT();
  return (
    <button
      type="button"
      className={`pin-button${pinned ? " on" : ""}`}
      disabled={onToggle === null}
      title={t(pinned ? "fields.initializers.unpin_titled" : "fields.initializers.pin_titled")}
      onClick={() => onToggle?.()}
    >
      {t(pinned ? "fields.initializers.unpin_button" : "fields.initializers.pin_button")}
    </button>
  );
}
