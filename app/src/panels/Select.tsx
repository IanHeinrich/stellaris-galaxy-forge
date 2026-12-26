import { wordingText, type Wording } from "../lib/i18n";
import { useT } from "../store/app/languageStore";

/** One entry of a drop-down: a message, or text already in the language shown. */
export type SelectChoice<T extends string> = { value: T } & Wording;

/** A drop-down over `choices`; it reports a choice, never the text the element hands back. */
export function Select<T extends string>({
  value,
  choices,
  onChange,
  className,
  label,
}: {
  value: T;
  choices: readonly SelectChoice<T>[];
  onChange(value: T): void;
  className?: string;
  label?: string;
}) {
  useT();
  return (
    <select
      className={className}
      aria-label={label}
      value={value}
      onChange={(e) => {
        const chosen = choices.find((choice) => choice.value === e.target.value);
        if (chosen !== undefined) onChange(chosen.value);
      }}
    >
      {choices.map((choice) => (
        <option key={choice.value} value={choice.value}>
          {wordingText(choice)}
        </option>
      ))}
    </select>
  );
}
