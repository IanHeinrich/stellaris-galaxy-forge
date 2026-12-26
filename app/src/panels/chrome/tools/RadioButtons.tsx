import type { KeyboardEvent, ReactNode } from "react";
import { radioStep } from "./radioStep";

/** One button of a `RadioButtons` row. */
export interface RadioChoice<T extends string> {
  value: T;
  label: ReactNode;
  title?: string;
  /** The button's name where `label` is a picture. */
  name?: string;
}

/**
 * A row of buttons of which `value` is the one chosen, null while none is. Tab stops at the row
 * once, on the chosen button, and the arrows, Home and End move the choice and do
 * nothing else.
 */
export function RadioButtons<T extends string>({
  label,
  choices,
  value,
  onPick,
  className = "segmented",
  buttonClassName,
}: {
  label: string;
  choices: readonly RadioChoice<T>[];
  value: T | null;
  onPick(value: T): void;
  className?: string;
  buttonClassName?: string;
}) {
  const at = choices.findIndex((c) => c.value === value);
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const to = radioStep(e, at, choices.length);
    if (to === null) return;
    e.preventDefault();
    e.stopPropagation();
    onPick(choices[to].value);
    e.currentTarget.querySelectorAll<HTMLElement>('[role="radio"]')[to]?.focus();
  };
  return (
    <div className={className} role="radiogroup" aria-label={label} onKeyDown={onKeyDown}>
      {choices.map((c, i) => (
        <button
          key={c.value}
          type="button"
          className={buttonClassName}
          tabIndex={i === Math.max(at, 0) ? 0 : -1}
          role="radio"
          aria-checked={i === at}
          aria-label={c.name}
          title={c.title}
          onClick={() => onPick(c.value)}
        >
          {c.label}
        </button>
      ))}
    </div>
  );
}
