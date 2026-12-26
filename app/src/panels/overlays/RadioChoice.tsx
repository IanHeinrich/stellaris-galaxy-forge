import type { ReactNode } from "react";

/** One choice of a `RadioChoice`: its words, whether it is the one chosen, and what picking it does. */
export interface RadioOption {
  key: string;
  label: ReactNode;
  checked: boolean;
  disabled?: boolean;
  onPick: () => void;
}

/**
 * Labelled radio buttons, `name` grouping them: a row after its `label`, or, `stacked`, one under
 * another with the label for a screen reader alone. `after` goes at the end.
 */
export function RadioChoice({
  label,
  name,
  options,
  after,
  stacked = false,
}: {
  label: string;
  name: string;
  options: readonly RadioOption[];
  after?: ReactNode;
  stacked?: boolean;
}) {
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className={stacked ? "radio-choice stacked" : "radio-choice"}
    >
      {!stacked && <span className="muted">{label}</span>}
      {options.map((option) => (
        <label key={option.key}>
          <input
            type="radio"
            name={name}
            checked={option.checked}
            disabled={option.disabled}
            onChange={option.onPick}
          />
          <span>{option.label}</span>
        </label>
      ))}
      {after}
    </div>
  );
}
