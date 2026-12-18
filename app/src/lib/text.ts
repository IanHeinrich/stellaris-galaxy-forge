import type { Progress } from "../generated/Progress";
import { intlLocale, t, type MessageKey } from "./i18n";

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

/** The number typed as `text`, or null for blank text or text that is no number. */
export function typedNumber(text: string): number | null {
  const n = Number(text);
  return text.trim() !== "" && Number.isFinite(n) ? n : null;
}

/** `1600` → `1,600`: a count or a cost as the game writes it, in the language shown. */
export function thousands(n: number): string {
  return n.toLocaleString(intlLocale("en-US"));
}

/** `3, "system"` → `3 systems`; `1, "lane"` → `1 lane`; `plural` for a noun that takes no `s`. */
export function counted(n: number, noun: string, plural = `${noun}s`): string {
  return `${n} ${n === 1 ? noun : plural}`;
}

const LIST_TYPES = { and: "conjunction", or: "disjunction" } as const;

/** `["a", "b", "c"], "and"` → `a, b and c`; `"or"` gives `a, b or c`; one item stands alone. */
export function listed(items: readonly string[], joiner: "and" | "or"): string {
  const locale = intlLocale("en-GB");
  return new Intl.ListFormat(locale, { style: "long", type: LIST_TYPES[joiner] }).format(items);
}

const DAY = 86400;

/** "14:02" today, "yesterday", then "3 Sep" and the year once it is not this one. */
export function formatWhen(seconds: number): string {
  const when = new Date(seconds * 1000);
  const midnight = new Date();
  midnight.setHours(0, 0, 0, 0);
  const startOfToday = midnight.getTime() / 1000;
  const locale = intlLocale(undefined);
  if (seconds >= startOfToday) {
    return when.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" });
  }
  if (seconds >= startOfToday - DAY) {
    return new Intl.RelativeTimeFormat(intlLocale("en"), { numeric: "auto" }).format(-1, "day");
  }
  const sameYear = when.getFullYear() === midnight.getFullYear();
  return when.toLocaleDateString(locale, {
    day: "numeric",
    month: "short",
    year: sameYear ? undefined : "numeric",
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
