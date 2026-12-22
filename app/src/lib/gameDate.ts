/** A save's date as the player types it and as the game writes it, `year.month.day`. */

const MONTHS = 12;
const DAYS = 30;
/** The years the game's own number holds. */
const MOST_YEARS = 2 ** 31 - 1;

/** `text` as the game writes a date, such as `2250.01.01`, or null for text that is no date. */
export function typedDate(text: string): string | null {
  const typed = /^(-?\d+)\.(\d{1,2})\.(\d{1,2})$/.exec(text.trim());
  if (typed === null) return null;
  const [year, month, day] = typed.slice(1).map(Number);
  if (Math.abs(year) > MOST_YEARS) return null;
  if (month < 1 || month > MONTHS || day < 1 || day > DAYS) return null;
  const twoDigits = (n: number) => String(n).padStart(2, "0");
  return `${year}.${twoDigits(month)}.${twoDigits(day)}`;
}
