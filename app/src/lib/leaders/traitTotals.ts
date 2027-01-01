/** What a trait does, by where that applies, a line of the game's text each. */
export interface EffectGroup {
  heading: string | null;
  lines: readonly string[];
}

/** A plain bonus, which the game writes number first in every language: "+5% Research Speed". */
const BONUS = /^([+-]\d+(?:\.\d+)?)(%?) (.+)$/;

/** A line's number and the words after it; `null` for a line that is not a plain bonus. */
export function splitBonus(line: string): { amount: string; words: string } | null {
  const match = BONUS.exec(line);
  return match && { amount: match[1] + match[2], words: match[3] };
}

function signed(hundredths: number): string {
  return `${hundredths > 0 ? "+" : ""}${hundredths / 100}`;
}

/**
 * The plain bonuses of `traits` added up, where at least two of them give the same one: the same bonus
 * under the same heading is one line. A line of another sort may be a condition on those under it, such as
 * "When NOT at war:", so the rest of its group is left out.
 */
export function traitTotals(traits: readonly (readonly EffectGroup[])[]): EffectGroup[] {
  const totals = new Map<string | null, Map<string, { sum: number; end: string }>>();
  let adds = false;
  for (const groups of traits) {
    for (const { heading, lines } of groups) {
      for (const line of lines) {
        const match = BONUS.exec(line);
        if (match === null) break;
        const end = `${match[2]} ${match[3]}`;
        const under = totals.get(heading) ?? new Map<string, { sum: number; end: string }>();
        totals.set(heading, under);
        adds ||= under.has(end);
        const sum = (under.get(end)?.sum ?? 0) + Math.round(Number(match[1]) * 100);
        under.set(end, { sum, end });
      }
    }
  }
  if (!adds) return [];
  return [...totals].map(([heading, under]) => ({
    heading,
    lines: [...under.values()].map(({ sum, end }) => signed(sum) + end),
  }));
}
