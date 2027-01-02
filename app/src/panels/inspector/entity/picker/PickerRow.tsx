import { useLayoutEffect, useRef } from "react";
import { plainGameText } from "../../../../lib/gameText";
import { EffectSummary } from "../../HoverCard";
import type { PickerItem } from "./PickerMenu";
import { pickerRowClass } from "./pickerRowClass";

/** What a row says under its name: its own line, its first effects, or for want of any its description. */
function RowLine({ item: { line, effects, description, unsure } }: { item: PickerItem }) {
  if (line !== undefined) return line;
  if (unsure && effects.length === 0 && !description) return null;
  if (effects.length > 0 || !description) return <EffectSummary effects={effects} />;
  return <span className="dp-line">{plainGameText(description)}</span>;
}

/** What a picker's row shows: its art, its name and what it gives, the parts it has and its add buttons. */
export function PickerRowCells({
  item,
  cursor,
  buttons = "tab",
  onPart,
  onAdd,
}: {
  item: PickerItem;
  /** The button the keyboard stands on; null for none. */
  cursor: number | null;
  /** Its buttons: reached by Tab, by the pointer alone where a list's own keys press them, or left out. */
  buttons?: "tab" | "pointer" | "none";
  /** Points at the part `key` names, or at none. */
  onPart: (key: string | null) => void;
  onAdd: (button: number) => void;
}) {
  return (
    <>
      {item.mark}
      {item.art !== undefined && (
        <span className={`dp-art${item.artClass === undefined ? "" : ` ${item.artClass}`}`}>
          {item.art}
        </span>
      )}
      <span className="dp-text">
        <span className={item.mono ? "l1 mono" : "l1"}>
          <span>{item.label}</span>
          {item.tags?.map((tag) => (
            <span key={tag} className="dp-tag">
              {tag}
            </span>
          ))}
        </span>
        <span className="l2">
          {item.yields}
          <RowLine item={item} />
        </span>
        {item.parts !== undefined && item.parts.length > 0 && (
          <span className="dp-parts" onMouseLeave={() => onPart(null)}>
            {item.parts.map(({ key, art, card }) => (
              <span key={key} role="img" aria-label={card.label} onMouseEnter={() => onPart(key)}>
                {art}
              </span>
            ))}
          </span>
        )}
        {item.notes?.map((note) => (
          <span key={note} className="dp-note">
            {note}
          </span>
        ))}
      </span>
      {buttons !== "none" && (
        <span className="dp-amounts">
          {item.buttons.map((button, i) => (
            <button
              key={i}
              type="button"
              tabIndex={buttons === "tab" ? undefined : -1}
              className={`dp-amount${cursor === i ? " active" : ""}`}
              aria-label={button.label}
              disabled={button.disabled}
              title={button.title}
              onClick={() => onAdd(i)}
              onDoubleClick={(e) => e.stopPropagation()}
            >
              {button.text}
            </button>
          ))}
        </span>
      )}
    </>
  );
}

/** One row of a picker's menu. */
export function PickerRow({
  item,
  id,
  lit,
  keyed,
  cursor,
  describedBy,
  onHover,
  onPart,
  onAdd,
}: {
  item: PickerItem;
  id: string;
  /** The card describes this row. */
  lit: boolean;
  /** The keyboard stands on this row, which scrolls into view before the card measures it. */
  keyed: boolean;
  /** The button the keyboard stands on, when it stands on this row and nothing else is lit. */
  cursor: number | null;
  /** The card's id, when it describes the row the keyboard stands on. */
  describedBy: string | undefined;
  onHover: () => void;
  /** Points at the part `key` names, or at none. */
  onPart: (key: string | null) => void;
  /** Adds by `button`, pressed in the row drawn as `el`. */
  onAdd: (button: number, el: HTMLElement | null) => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (keyed) ref.current?.scrollIntoView?.({ block: "nearest" });
  }, [keyed]);
  return (
    <div
      ref={ref}
      id={id}
      className={lit ? `${pickerRowClass(item)} active` : pickerRowClass(item)}
      aria-describedby={describedBy}
      onMouseEnter={onHover}
    >
      <PickerRowCells
        item={item}
        cursor={cursor}
        onPart={onPart}
        onAdd={(button) => onAdd(button, ref.current)}
      />
    </div>
  );
}
