import type { Progress } from "../generated/Progress";
import { formatLocale, intlLocale, t, type MessageKey } from "./i18n";
import { formatList, type ListJoin } from "./i18n/format";

/** `["gas", "giant"]` → `Gas Giant`; empty words are dropped and `special` overrides a word. */
export function titleCase(words: readonly string[], special: Record<string, string> = {}): string {
  return words
    .filter((w) => w !== "")
    .map((w) => special[w] ?? w[0].toUpperCase() + w.slice(1))
    .join(" ");
}

/** `habitable class` → `Habitable class`: words as they start a line. */
export function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** `ship_role_science` → `Ship Role Science`: a key's words, for when nothing names it. */
export function keyWords(key: string): string {
  return titleCase(key.split("_"));
}

const ACCENTS = /[\u0300-\u036f]/g;
const APOSTROPHES = /['\u2018\u2019\u02bc`]/g;

/** A text, or the several of a row, as a search compares it: no capitals, accents or apostrophes. */
export function searchText(text: string | readonly string[]): string {
  const all = typeof text === "string" ? text : text.join(" ");
  return all.normalize("NFD").replace(ACCENTS, "").replace(APOSTROPHES, "").toLowerCase();
}

/** `infernal_03` → `Infernal 3`: a key's words, its numbers without the zeros they start with. */
export function numberedWords(key: string): string {
  return keyWords(key.replace(/_0+(?=\d)/g, "_"));
}

/** The number typed as `text`, or null for blank text or text that is no number. */
export function typedNumber(text: string): number | null {
  const n = Number(text);
  return text.trim() !== "" && Number.isFinite(n) ? n : null;
}

/** `1600` → `1,600`: a count or a cost as the game writes it, in the language shown. */
export function thousands(n: number): string {
  return n.toLocaleString(intlLocale("en-US"));
}

/** `["a", "b", "c"], "and"` → `a, b and c`, in the language shown; one item stands alone. */
export function listed(items: readonly string[], joiner: ListJoin): string {
  return formatList(items, joiner, formatLocale());
}

const DAY = 86400;

/** "14:02" today, "yesterday", then "3 Sep" and the year once it is not this one. */
export function formatWhen(seconds: number): string {
  const when = new Date(seconds * 1000);
  const startOfToday = midnight(new Date()) / 1000;
  if (seconds >= startOfToday) return timeOfDay(when);
  if (seconds >= startOfToday - DAY) return daysAgo(1);
  return shortDate(when);
}

/** "today, 14:02", "yesterday, 22:10", then "8 Dec, 20:40", as `formatWhen` writes the date. */
export function formatDayTime(when: Date): string {
  const days = Math.round((midnight(new Date()) - midnight(when)) / (DAY * 1000));
  const day = days === 0 || days === 1 ? daysAgo(days) : shortDate(when);
  return t("common.time.day_and_time", { day, time: timeOfDay(when) });
}

/** When the day `when` falls on began, in milliseconds. */
function midnight(when: Date): number {
  return new Date(when).setHours(0, 0, 0, 0);
}

function timeOfDay(when: Date): string {
  return when.toLocaleTimeString(intlLocale(undefined), { hour: "2-digit", minute: "2-digit" });
}

/** "today", "yesterday". */
function daysAgo(days: number): string {
  const relative = new Intl.RelativeTimeFormat(intlLocale("en"), { numeric: "auto" });
  return relative.format(-days, "day");
}

function shortDate(when: Date): string {
  const sameYear = when.getFullYear() === new Date().getFullYear();
  return when.toLocaleDateString(intlLocale(undefined), {
    day: "numeric",
    month: "short",
    year: sameYear ? undefined : "numeric",
  });
}

/**
 * "12 December" or "12 December 2026": the day a `YYYY-MM-DD` names, with its year unless it is this
 * one and `year` is left to that. Text that names no day stands as it is.
 */
export function dayText(day: string, year: "always" | "past"): string {
  const [y, m, d] = day.split("-").map(Number);
  // Read by its parts, since `new Date(day)` is midnight in Greenwich and can show the day before.
  const when = new Date(y, m - 1, d);
  if (Number.isNaN(when.getTime())) return day;
  return when.toLocaleDateString(intlLocale(undefined), {
    day: "numeric",
    month: "long",
    year: year === "past" && y === new Date().getFullYear() ? undefined : "numeric",
  });
}

const AGO_UNITS: [seconds: number, unit: Intl.RelativeTimeFormatUnit][] = [
  [DAY, "day"],
  [3600, "hour"],
  [60, "minute"],
];

/** "just now", "4 minutes ago", "3 hours ago", "2 days ago": how long before `now` it was. */
export function savedAgo(seconds: number, now: number): string {
  const elapsed = Math.max(0, now - seconds);
  const ago = new Intl.RelativeTimeFormat(intlLocale("en"), { numeric: "always" });
  for (const [length, unit] of AGO_UNITS) {
    if (elapsed >= length) return ago.format(-Math.floor(elapsed / length), unit);
  }
  return t("common.time.just_now");
}

/** `2.0 MB`, `640 KB`: a file's size, in the language shown. */
export function formatSize(bytes: number): string {
  if (bytes < 1 << 20) {
    return t("common.size.kilobytes", { size: Math.max(1, Math.round(bytes / 1024)) });
  }
  const size = (bytes / (1 << 20)).toLocaleString(intlLocale("en-US"), {
    minimumFractionDigits: 1,
    maximumFractionDigits: 1,
  });
  return t("common.size.megabytes", { size });
}

const GAME_DATA_PHASE: Record<string, MessageKey> = {
  discover: "common.game_data_phase.discover",
  definitions: "common.game_data_phase.definitions",
  localisation: "common.game_data_phase.localisation",
  done: "common.game_data_phase.done",
};

/** "reading localisation · 43%" for the game-data pill and the start screen. */
export function phaseLabel(progress: Progress | null): string {
  const percent = String(Math.round((progress?.fraction ?? 0) * 100));
  const phase = GAME_DATA_PHASE[progress?.phase ?? ""];
  return phase === undefined
    ? t("common.percent", { percent })
    : t("common.game_data_phase.with_percent", { phase: t(phase), percent });
}
