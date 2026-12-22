import type { ReactNode } from "react";
import type { Sends } from "../lib/knownProblems";
import { typedNumber } from "../lib/text";
import { useT } from "../store/languageStore";
import { IconPicker, PickerTrigger, type IconPickerItem } from "./IconPicker";
import { useDraft } from "./useDraft";
import { useSending } from "./useKnownProblem";
import "./panels.css";

function classes(...names: (string | false | undefined)[]): string {
  return names.filter(Boolean).join(" ");
}

/** What every editable field shares: its accessible name, the op it sends, and why it cannot take an edit now. */
interface FieldBase {
  label: string;
  /** The op a commit sends; null for a field that edits something of the app's own. */
  sends: Sends | null;
  /** Set when the field cannot take an edit: it shows disabled, and says why on hover. */
  disabledReason?: string;
}

type TextFieldProps = FieldBase & {
  className?: string;
  id?: string;
  title?: string;
  placeholder?: string;
  /** What the field shows until it is focused, when that differs from the text it edits. */
  display?: string;
  /** Takes the focus as it is first drawn, for a field the player has just asked for. */
  autoFocus?: boolean;
  /** Called once the field is done with: after a commit, and when Escape abandons the edit. */
  onDone?: () => void;
} & (
    | {
        kind: "number";
        value: number;
        decimals?: number;
        step?: number;
        onCommit: (v: number) => void;
      }
    | { kind: "text"; value: string; onCommit: (v: string) => void }
  );

function fieldText(props: TextFieldProps): string {
  if (props.kind === "text") return props.value;
  return props.decimals === undefined ? String(props.value) : props.value.toFixed(props.decimals);
}

/**
 * A text or number the user types: commits on Enter or blur when the text differs from the shown
 * one; Escape abandons the edit.
 */
export function TextField(props: TextFieldProps) {
  const shown = fieldText(props);
  const { disabledReason, title } = useSending(props);
  const disabled = disabledReason !== undefined;
  const { draft, startDraft, inputProps } = useDraft({
    shown,
    onDone: props.onDone,
    onCommit: (text) => {
      if (props.kind === "text") {
        props.onCommit(text);
        return;
      }
      const n = typedNumber(text);
      if (n !== null) props.onCommit(n);
    },
  });
  return (
    <span
      className={classes("edit-field", "edit-text", disabled && "disabled", props.className)}
      title={disabledReason ?? title}
    >
      <input
        type={props.kind}
        id={props.id}
        step={props.kind === "number" ? (props.step ?? 1) : undefined}
        aria-label={props.label}
        placeholder={props.placeholder}
        disabled={disabled}
        autoFocus={props.autoFocus}
        value={draft ?? props.display ?? shown}
        onFocus={() => {
          if (props.display !== undefined) startDraft();
        }}
        {...inputProps}
      />
      <span className="edit-field-icon" aria-hidden="true">
        ✎
      </span>
    </span>
  );
}

/** A choice from a list, each item with its icon: the picker's button in the field style. */
export function PickerField({
  label,
  sends,
  current,
  items,
  title,
  disabledReason,
  empty,
  onOpen,
  onActive,
  onPick,
}: FieldBase & {
  current: IconPickerItem;
  items: readonly IconPickerItem[];
  title?: string;
  empty?: ReactNode;
  onOpen?: () => void;
  onActive?: (key: string | null) => void;
  onPick: (key: string) => void;
}) {
  const shown = useSending({ sends, disabledReason, title });
  return (
    <IconPicker
      label={label}
      title={shown.disabledReason ?? shown.title}
      disabled={shown.disabledReason !== undefined}
      current={current}
      items={items}
      empty={empty}
      triggerClassName="edit-field"
      onOpen={onOpen}
      onActive={onActive}
      onPick={onPick}
    />
  );
}

/** A choice made in a dialog of its own: a picker's button that opens the dialog, not a list. */
export function DialogField({
  label,
  sends,
  text,
  title,
  disabledReason,
  onOpen,
}: FieldBase & { text: string; title?: string; onOpen: () => void }) {
  const shown = useSending({ sends, disabledReason, title });
  return (
    <PickerTrigger
      className="edit-field"
      popup="dialog"
      label={label}
      current={{ key: "", label: text }}
      title={shown.disabledReason ?? shown.title}
      disabled={shown.disabledReason !== undefined}
      onClick={onOpen}
    />
  );
}

/** One colour a swatch field offers; one with no `color` is named without a swatch. */
export interface Swatch {
  key: string;
  label: string;
  color?: string;
}

function swatchItem(swatch: Swatch): IconPickerItem {
  return {
    key: swatch.key,
    label: swatch.label,
    icon:
      swatch.color === undefined ? undefined : (
        <span className="swatch" style={{ background: swatch.color }} />
      ),
  };
}

/** A colour picked from a palette, shown as its swatch and its name. */
export function SwatchField({
  current,
  swatches,
  ...rest
}: FieldBase & {
  current: Swatch;
  swatches: readonly Swatch[];
  title?: string;
  onOpen?: () => void;
  onPick: (key: string) => void;
}) {
  return <PickerField current={swatchItem(current)} items={swatches.map(swatchItem)} {...rest} />;
}

/**
 * A yes or no, as a labelled checkbox in the field style. In an edit block it starts at the field
 * column and takes the rest of the row, so a long label wraps after its checkbox. `mixed` shows it
 * partly ticked, for a value that is yes on some of what it edits; a click then ticks it.
 */
export function ToggleField({
  label,
  sends,
  lead,
  checked,
  mixed = false,
  title,
  disabledReason,
  onChange,
}: FieldBase & {
  /** Drawn between the checkbox and the label, such as a swatch. */
  lead?: ReactNode;
  checked: boolean;
  mixed?: boolean;
  title?: string;
  onChange: (checked: boolean) => void;
}) {
  const shown = useSending({ sends, disabledReason, title });
  const disabled = shown.disabledReason !== undefined;
  return (
    <label
      className={classes("edit-field", "edit-toggle", disabled && "disabled")}
      title={shown.disabledReason ?? shown.title}
    >
      <input
        type="checkbox"
        checked={checked}
        ref={(input) => {
          if (input !== null) input.indeterminate = mixed;
        }}
        disabled={disabled}
        onChange={(e) => onChange(e.currentTarget.checked)}
      />
      {lead}
      {label}
    </label>
  );
}

/** The editable fields a page opens with, under a small title, each row a label and its field. */
export function EditBlock({
  title,
  className,
  children,
}: {
  title: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className={classes("edit-block", className)} role="group" aria-label={title}>
      <div className="edit-block-title">{title}</div>
      <div className="edit-grid">{children}</div>
    </div>
  );
}

/** One row of an edit block: what the field is, after its icon where it has one, then the field. */
export function EditRow({
  label,
  lead,
  children,
}: {
  label: string;
  /** Drawn before the label, such as an icon. */
  lead?: ReactNode;
  children: ReactNode;
}) {
  return (
    <>
      <span className={classes("edit-label", lead !== undefined && "led")}>
        {lead}
        {label}
      </span>
      <span className="edit-cell">{children}</span>
    </>
  );
}

/** A line under the fields of an edit block, across the whole row; `warn` for a warning. */
export function EditNote({
  children,
  title,
  warn = false,
}: {
  children: ReactNode;
  title?: string;
  warn?: boolean;
}) {
  return (
    <div className={classes("edit-note", warn && "warn")} title={title}>
      {children}
    </div>
  );
}

/** The foot of a page with editable fields: how to tell them from the information around them. */
export function EditKey() {
  const t = useT();
  return (
    <div className="edit-key">
      <span className="edit-field edit-key-sample" aria-hidden="true">
        Aa
      </span>
      {t("fields.edit_key.text")}
    </div>
  );
}
