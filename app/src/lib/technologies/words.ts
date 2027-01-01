/** The words of a search, and how alike two of them are. */
import { searchText } from "../text";

/** A word without the s of its plural. */
export function stem(word: string): string {
  return word.length > 3 && /[^s]s$/.test(word) ? word.slice(0, -1) : word;
}

/** The words of `text` in lower case, without accents, apostrophes or plurals. */
export function wordsOf(text: string): string[] {
  return (searchText(text).match(/[\p{L}\p{N}]+/gu) ?? []).map(stem);
}

/**
 * How many letters are added, missing, wrong or swapped between two words, or more than `most`
 * where their lengths alone are further apart.
 */
export function slips(a: string, b: string, most: number): number {
  if (Math.abs(a.length - b.length) > most) return most + 1;
  let last: number[] = [];
  let row = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    const before = last;
    last = row;
    row = [i];
    for (let k = 1; k <= b.length; k++) {
      const wrong = a[i - 1] === b[k - 1] ? 0 : 1;
      row[k] = Math.min(last[k] + 1, row[k - 1] + 1, last[k - 1] + wrong);
      if (i > 1 && k > 1 && a[i - 1] === b[k - 2] && a[i - 2] === b[k - 1]) {
        row[k] = Math.min(row[k], before[k - 2] + 1);
      }
    }
  }
  return row[b.length];
}
