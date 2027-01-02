import type { MessageKey } from "../../../lib/i18n";
import { typedNumber } from "../../../lib/text";

/** The numbers a field takes: from `min`, up to `max` where there is a most. */
export interface NumberRange {
  min: number;
  max?: number;
  /** What the field takes within them, and what it says of a number it doesn't. */
  rule?: { takes(value: number): boolean; refusal: MessageKey };
}

/** What text typed into a number field comes to: a number to take, one out of its range, or none. */
export type Typed = { kind: "taken"; value: number } | { kind: "refused" } | { kind: "none" };

export function typedInto(text: string, range: NumberRange | undefined): Typed {
  const value = typedNumber(text);
  if (value === null) return { kind: "none" };
  const { min, max = Infinity, rule } = range ?? { min: -Infinity };
  const refused = value < min || value > max || rule?.takes(value) === false;
  return refused ? { kind: "refused" } : { kind: "taken", value };
}
