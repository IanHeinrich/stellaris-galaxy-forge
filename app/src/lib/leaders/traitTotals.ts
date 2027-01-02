/** What a trait does, by where that applies, a line of the game's text each. */
export interface EffectGroup {
  heading: string | null;
  lines: readonly string[];
}

/** The game's colour for a good number, and for a bad one. */
type Tone = "G" | "R";

/**
 * A plain bonus, which the game writes number first in every language: "§G+5%§! Research Speed". A
 * number that may be good or bad has no colour.
 */
const BONUS = /^(?:§([GR]))?([+-]\d+(?:\.\d+)?)(%?)(?:§!)? (.+)$/;

/** A line's number and the words after it; `null` for a line that is not a plain bonus. */
export function splitBonus(
  line: string,
): { tone: Tone | null; amount: string; words: string } | null {
  const match = BONUS.exec(line);
  if (match === null) return null;
  return {
    tone: (match[1] as Tone | undefined) ?? null,
    amount: match[2] + match[3],
    words: match[4],
  };
}

interface Total {
  hundredths: number;
  /** What follows the number: a percent sign or nothing, then the words. */
  end: string;
  /** Whether more of it is good; `null` for one that may be either. */
  moreIsGood: boolean | null;
}

function totalLine({ hundredths, end, moreIsGood }: Total): string {
  const [unit, words] = end.startsWith("%") ? ["%", end.slice(1)] : ["", end];
  const amount = `${hundredths > 0 ? "+" : ""}${hundredths / 100}${unit}`;
  if (moreIsGood === null || hundredths === 0) return amount + words;
  return `§${hundredths > 0 === moreIsGood ? "G" : "R"}${amount}§!${words}`;
}

/**
 * The plain bonuses of `traits` added up, where at least two of them give the same one: the same bonus
 * under the same heading is one line. A line of another sort may be a condition on those under it, such as
 * "When NOT at war:", so the rest of its group is left out.
 */
export function traitTotals(traits: readonly (readonly EffectGroup[])[]): EffectGroup[] {
  const totals = new Map<string | null, Map<string, Total>>();
  let adds = false;
  for (const groups of traits) {
    for (const { heading, lines } of groups) {
      for (const line of lines) {
        const match = BONUS.exec(line);
        if (match === null) break;
        const amount = Math.round(Number(match[2]) * 100);
        const end = `${match[3]} ${match[4]}`;
        const under = totals.get(heading) ?? new Map<string, Total>();
        totals.set(heading, under);
        adds ||= under.has(end);
        under.set(end, {
          hundredths: (under.get(end)?.hundredths ?? 0) + amount,
          end,
          moreIsGood: match[1] === undefined ? null : (match[1] === "G") === amount > 0,
        });
      }
    }
  }
  if (!adds) return [];
  return [...totals].map(([heading, under]) => ({
    heading,
    lines: [...under.values()].map(totalLine),
  }));
}
