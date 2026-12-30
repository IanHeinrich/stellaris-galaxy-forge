import {
  useEffect,
  useId,
  useRef,
  useState,
  type ComponentProps,
  type KeyboardEvent,
  type ReactNode,
} from "react";
import { focusReturning } from "../store/app/focusReturning";
import { comboMatches, firstHighlight } from "./comboMatches";
import { EditRow } from "./EditField";
import { listStep } from "./gridKeys";
import { ENTER, ESCAPE } from "./keys";
import "./panels.css";

/** One row a combo field offers: its name, which typing filters on, and what it shows beside it. */
export interface ComboItem {
  key: string;
  label: string;
  /** Drawn before the name. */
  icon?: ReactNode;
  detail?: ReactNode;
  aside?: ReactNode;
  /** Set when the row cannot be picked: it shows disabled, and says why on hover. */
  disabledReason?: string;
  /** Set when the highlight starts below this row, so Enter takes it only once it is chosen. */
  passedOver?: boolean;
}

/** How many rows the list shows before it asks for more letters. */
const ROWS_SHOWN = 6;

/** What one row of the list shows. */
export function ComboRowContent({ item }: { item: ComboItem }) {
  return (
    <>
      <span className="combo-label">
        {item.icon !== undefined && <span className="combo-icon">{item.icon}</span>}
        {item.label}
      </span>
      <span className="combo-detail">{item.detail}</span>
      <span className="combo-aside">{item.aside}</span>
    </>
  );
}

/**
 * A choice typed for: the field shows `value` until something is typed, and focusing it lists
 * `items` in their order, filtered by what is typed. Arrows move, Enter picks, Escape or leaving the field closes it.
 * Given the focus back, as a dialog closes or a save is asked for, it stays closed until it is typed in, clicked or an
 * arrow is pressed.
 * `note` is told the highlighted row while the list is open, and shows as the list's last line;
 * told null while it is closed, it shows under the field.
 */
export function ComboField({
  label,
  value,
  items,
  disabledReason,
  title,
  more,
  empty,
  note,
  onSought,
  onPick,
}: {
  label: string;
  value: string;
  items: readonly ComboItem[];
  disabledReason?: string;
  title?: string;
  /** The last row while more items match than the list shows. */
  more: string;
  /** The list's one row while nothing matches. */
  empty: string;
  note?: (active: ComboItem | null) => ReactNode;
  /** Set while the field is asked for by name: it takes the focus, which opens its list, and calls this. */
  onSought?: () => void;
  onPick: (key: string) => void;
}) {
  const [query, setQuery] = useState<string | null>(null);
  const [moved, setMoved] = useState<number | null>(null);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (onSought === undefined) return;
    input.current?.focus();
    onSought();
  }, [onSought]);
  const id = useId();
  const disabled = disabledReason !== undefined;
  const open = query !== null && !disabled;
  const matches = open ? comboMatches(items, query) : [];
  const shown = matches.slice(0, ROWS_SHOWN);
  const active = moved ?? firstHighlight(shown);
  const highlighted = shown[Math.min(active, shown.length - 1)] ?? null;
  const optionId = (i: number) => `${id}-${i}`;

  const show = () => {
    setQuery("");
    setMoved(null);
  };
  const close = () => setQuery(null);
  const pick = (item: ComboItem) => {
    if (item.disabledReason !== undefined) return;
    close();
    input.current?.blur();
    onPick(item.key);
  };

  // The app's own keys act on the selection and the cut, so a key the field takes goes no further.
  const onKeyDown = (e: KeyboardEvent) => {
    const arrow = e.key === "ArrowDown" || e.key === "ArrowUp";
    const to = arrow ? listStep(e.key, active, shown.length, { wrap: true }) : null;
    if (e.key === ESCAPE) {
      close();
      input.current?.blur();
    } else if (!open && arrow) show();
    else if (!open || shown.length === 0) return;
    else if (to !== null) setMoved(to);
    else if (e.key === ENTER && highlighted !== null) pick(highlighted);
    else return;
    e.preventDefault();
    e.stopPropagation();
  };

  const line = note?.(open ? highlighted : null);
  return (
    <span className="combo-field">
      <span
        className={
          disabled ? "edit-field edit-text combo-box disabled" : "edit-field edit-text combo-box"
        }
        title={disabledReason ?? title}
      >
        <input
          ref={input}
          type="text"
          role="combobox"
          aria-label={label}
          aria-expanded={open}
          aria-controls={`${id}-list`}
          aria-activedescendant={
            highlighted === null ? undefined : optionId(shown.indexOf(highlighted))
          }
          aria-autocomplete="list"
          disabled={disabled}
          value={query ?? value}
          placeholder={value}
          onFocus={(e) => {
            if (focusReturning()) e.currentTarget.select();
            else show();
          }}
          onClick={open ? undefined : show}
          onChange={(e) => {
            setQuery(e.target.value);
            setMoved(null);
          }}
          onBlur={close}
          onKeyDown={onKeyDown}
        />
        <span className="edit-field-icon" aria-hidden="true">
          ▾
        </span>
      </span>
      {open && (
        <ul className="combo-pop pop-surface" id={`${id}-list`} role="listbox" aria-label={label}>
          {shown.length === 0 && (
            <li className="combo-more muted" role="presentation">
              {empty}
            </li>
          )}
          {shown.map((item, i) => (
            <li
              key={item.key}
              id={optionId(i)}
              role="option"
              aria-selected={item === highlighted}
              aria-disabled={item.disabledReason !== undefined || undefined}
              title={item.disabledReason}
              className={item === highlighted ? "combo-option active" : "combo-option"}
              onMouseMove={item === highlighted ? undefined : () => setMoved(i)}
              onMouseDown={(e) => {
                e.preventDefault();
                pick(item);
              }}
            >
              <ComboRowContent item={item} />
            </li>
          ))}
          {matches.length > shown.length && (
            <li className="combo-more muted" role="presentation">
              {more}
            </li>
          )}
          {line !== undefined && line !== null && (
            <li className="combo-more combo-note" role="presentation">
              {line}
            </li>
          )}
        </ul>
      )}
      {!open && line !== undefined && line !== null && <span className="combo-note">{line}</span>}
    </span>
  );
}

/** A combo field as a row of an edit block, under the field's own label. */
export function ComboEditRow(props: ComponentProps<typeof ComboField>) {
  return (
    <EditRow label={props.label}>
      <ComboField {...props} />
    </EditRow>
  );
}
