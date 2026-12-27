import { useEffect, useId, useRef, useState, type CSSProperties, type Ref } from "react";
import { useT } from "../../../store/app/languageStore";
import { ENTER, ESCAPE } from "../../keys";
import { useDraft } from "../../useDraft";
import { settleOnPress } from "./settleOnPress";
import { typedInto, type NumberRange } from "./typedInto";
import "../../panels.css";
import "../chrome.css";
import "./tools.css";

/** The decimals a field shows for `step`: one, or two where the step is finer. */
function decimalsFor(step: number): number {
  const finer = String(step).split(".")[1]?.length ?? 0;
  return Math.min(2, Math.max(1, finer));
}

/** `value` as a field shows it, to `decimals` places with trailing zeros dropped: 101.3, 0, -1234.5. */
function shownNumber(value: number, decimals: number): string {
  return String(Number(value.toFixed(decimals)));
}

/** How many characters the widest value of `range` takes; an open end leaves room for -1234. */
function widestChars(range: NumberRange | undefined, decimals: number): number {
  const digits = (v: number | undefined) =>
    v === undefined ? 4 : String(Math.trunc(Math.abs(v))).length;
  const sign = range === undefined || range.min < 0 ? 1 : 0;
  return sign + Math.max(digits(range?.min), digits(range?.max)) + 1 + decimals;
}

/** Says which numbers a field takes, once it was given another. */
function RangeNote({
  id,
  range,
  decimals,
  ref,
}: {
  id: string;
  range: NumberRange;
  decimals: number;
  ref: Ref<HTMLSpanElement>;
}) {
  const t = useT();
  const min = shownNumber(range.min, decimals);
  return (
    <span ref={ref} id={id} className="number-field-note warn" role="alert">
      {range.rule !== undefined
        ? t(range.rule.refusal)
        : range.max === undefined
          ? t("chrome.number_field.at_least", { min })
          : t("chrome.number_field.between", { min, max: shownNumber(range.max, decimals) })}
    </span>
  );
}

/**
 * A number the player types, applied on Enter or when the field loses focus; Escape abandons it.
 * The field can be emptied while typing: it keeps its value until it is given another, and says
 * which numbers it takes when it can't take one. It shows its value to a decimal place, two for a
 * finer `step`, and is wide enough for any value of `range`; what is typed applies as typed, on
 * Enter even when it reads as the value shown, and before a press anywhere else acts. A field that
 * can come to stand for something else takes a `key` that says what it stands for. `unit` is shown
 * after the number.
 */
export function NumberField({
  value,
  onApply,
  label,
  range,
  step = 1,
  title,
  unit = "",
}: {
  value: number;
  onApply(value: number): void;
  label: string;
  range?: NumberRange;
  step?: number;
  title?: string;
  unit?: string;
}) {
  const decimals = decimalsFor(step);
  const shown = shownNumber(value, decimals);
  const typed = useRef(false);
  /** The value kept when a number was refused, so the note goes once the value changes. */
  const [keptAt, setKeptAt] = useState<number | null>(null);
  const refused = keptAt === value;
  const note = useId();
  const input = useRef<HTMLInputElement>(null);
  const noteLine = useRef<HTMLSpanElement>(null);
  const apply = (text: string) => {
    const given = typedInto(text, range);
    if (given.kind === "taken") onApply(given.value);
    setKeptAt(given.kind === "refused" ? value : null);
  };
  const { draft, inputProps } = useDraft({ shown, onCommit: apply });
  const settle = () => {
    typed.current = false;
    inputProps.onBlur();
  };
  useEffect(() => {
    if (draft === null) return;
    return settleOnPress(input, () => {
      settle();
      return typedInto(draft, range).kind !== "refused";
    });
  });
  useEffect(() => {
    if (refused) noteLine.current?.scrollIntoView({ block: "nearest" });
  }, [refused]);
  return (
    <span className="number-field">
      <span className="edit-field edit-text" title={title}>
        <input
          ref={input}
          type="number"
          min={range?.min}
          max={range?.max}
          step={step}
          aria-label={label}
          aria-describedby={refused ? note : undefined}
          style={{ "--chars": widestChars(range, decimals) } as CSSProperties}
          value={draft ?? shown}
          {...inputProps}
          onChange={(e) => {
            typed.current = true;
            setKeptAt(null);
            inputProps.onChange(e);
          }}
          onBlur={settle}
          onKeyDown={(e) => {
            if (e.key === ENTER && typed.current) {
              const text = e.currentTarget.value;
              // The draft only commits when it differs from the shown text, which is rounded: 0 typed over 0.04 must still apply.
              if (text === shown) apply(text);
              // Enter also submits a form or picks a row around the field, which waits for a number it takes.
              if (typedInto(text, range).kind === "refused") {
                e.preventDefault();
                e.stopPropagation();
              }
            }
            if (e.key === ESCAPE) setKeptAt(null);
            // A window's keys and its form's Enter work only while the focus is inside.
            if (e.key === ENTER && e.currentTarget.closest('form, [role="dialog"]')) settle();
            else inputProps.onKeyDown(e);
          }}
        />
        {unit !== "" && <span className="muted">{unit}</span>}
        <span className="edit-field-icon" aria-hidden="true">
          ✎
        </span>
      </span>
      {refused && range !== undefined && (
        <RangeNote ref={noteLine} id={note} range={range} decimals={decimals} />
      )}
    </span>
  );
}
