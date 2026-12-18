import { LOCALES_URL } from "../../generated/shell";
import { ENGLISH_TAG } from "./catalogue";
import { PSEUDO } from "./pseudo";

/** A language Stellaris ships: its localisation folder, its BCP 47 tag and its name in itself. */
export interface Language {
  folder: string;
  tag: string;
  name: string;
}

export const ENGLISH_FOLDER = "english";

/** The languages Stellaris ships, in the order the picker lists them. */
export const LANGUAGES: readonly Language[] = [
  { folder: ENGLISH_FOLDER, tag: ENGLISH_TAG, name: "English" },
  { folder: "simp_chinese", tag: "zh-Hans", name: "简体中文" },
  { folder: "russian", tag: "ru", name: "Русский" },
  { folder: "spanish", tag: "es", name: "Español" },
  { folder: "braz_por", tag: "pt-BR", name: "Português do Brasil" },
  { folder: "german", tag: "de", name: "Deutsch" },
  { folder: "french", tag: "fr", name: "Français" },
  { folder: "polish", tag: "pl", name: "Polski" },
  { folder: "japanese", tag: "ja", name: "日本語" },
  { folder: "korean", tag: "ko", name: "한국어" },
];

/** What the player picks: a Stellaris language by its folder, or the pseudo locale in development. */
export type LanguagePick = string;

/** Whether `value` is a pick the picker offers now. */
export function isLanguagePick(value: unknown): value is LanguagePick {
  if (value === PSEUDO) return import.meta.env.DEV;
  return LANGUAGES.some((l) => l.folder === value);
}

/** The language a localisation folder names, if Stellaris ships it. */
export function languageOf(folder: string): Language | undefined {
  return LANGUAGES.find((l) => l.folder === folder);
}

/** A language's name in itself, or its folder for one Stellaris doesn't ship. */
export function languageName(folder: string): string {
  return languageOf(folder)?.name ?? folder;
}

/** The first of the system's languages Stellaris ships: by whole tag, then by its language alone. */
export function systemLanguage(tags: readonly string[]): string | null {
  for (const tag of tags) {
    const lower = tag.toLowerCase();
    const whole = LANGUAGES.find((l) => l.tag.toLowerCase() === lower);
    const base = LANGUAGES.find((l) => l.tag.split("-")[0] === lower.split("-")[0]);
    const found = whole ?? base;
    if (found) return found.folder;
  }
  return null;
}

/** The language followed without a pick, and where it came from. */
export interface AutomaticLanguage {
  language: string;
  from: "stellaris" | "system" | "default";
}

/** Stellaris's own setting, then the system's languages, then English. */
export function automaticLanguage(
  stellaris: string | null,
  system: readonly string[],
): AutomaticLanguage {
  if (stellaris !== null) return { language: stellaris, from: "stellaris" };
  const fromSystem = systemLanguage(system);
  if (fromSystem !== null) return { language: fromSystem, from: "system" };
  return { language: ENGLISH_FOLDER, from: "default" };
}

/** Where the game names come from and which locale's text the app shows. */
export interface ChosenLanguage {
  /** The localisation folder game names are read from. */
  language: string;
  /** The locale the app's text shows in: one it has text in, English, or the pseudo locale. */
  text: string;
  /** The language followed without a pick. */
  automatic: AutomaticLanguage;
}

/**
 * The player's pick, then Stellaris's own setting, then the system's languages, then English.
 * App text follows the language where `hasText` says the app has it, English otherwise; the
 * pseudo locale changes the text alone.
 */
export function chooseLanguage(
  pick: LanguagePick | null,
  stellaris: string | null,
  system: readonly string[],
  hasText: (tag: string) => boolean,
): ChosenLanguage {
  const automatic = automaticLanguage(stellaris, system);
  if (pick === PSEUDO) return { language: automatic.language, text: PSEUDO, automatic };
  const language = pick ?? automatic.language;
  const tag = languageOf(language)?.tag;
  const text = tag !== undefined && hasText(tag) ? tag : ENGLISH_TAG;
  return { language, text, automatic };
}

/** Where the locale `tag`'s files are on GitHub, for a player who wants to correct them. */
export function localeFilesUrl(tag: string): string {
  return `${LOCALES_URL}${tag}`;
}
