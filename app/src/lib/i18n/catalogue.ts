import type { Message } from "./format";

/** The language the app's text is written in, and falls back to key by key. */
export const ENGLISH_TAG = "en";

/** One translated line: its text and the fingerprint of the English it was translated from. */
export interface TranslatedEntry {
  text: Message;
  from: string;
}

/** What a locale folder's `_meta.json` says about it. */
export interface LocaleMeta {
  machineTranslated?: boolean;
}

/** A translation's messages by key. */
export type Catalogue = ReadonlyMap<string, Message>;

const AREA_FILES = import.meta.glob<Record<string, TranslatedEntry>>(
  ["../../locales/*/*.json", "!../../locales/en/*.json", "!../../locales/*/_meta.json"],
  { import: "default" },
);

const META = import.meta.glob<LocaleMeta>("../../locales/*/_meta.json", {
  eager: true,
  import: "default",
});

function tagOf(path: string): string {
  return path.split("/").at(-2) ?? "";
}

/** The tags of the locales the app has text in, English first: one per folder under `locales/`. */
export const TEXT_LOCALES: readonly string[] = [
  ENGLISH_TAG,
  ...new Set(Object.keys(AREA_FILES).map(tagOf)),
];

/** Whether the app has text in the locale `tag`. */
export function hasAppText(tag: string): boolean {
  return TEXT_LOCALES.includes(tag);
}

/** Whether the locale `tag`'s text was translated by machine, as its `_meta.json` says. */
export function machineTranslated(tag: string): boolean {
  return META[`../../locales/${tag}/_meta.json`]?.machineTranslated === true;
}

/** Reads the translation into `tag`; null for English, which needs none. */
export async function loadCatalogue(tag: string): Promise<Catalogue | null> {
  if (tag === ENGLISH_TAG) return null;
  const files = Object.entries(AREA_FILES).filter(([path]) => tagOf(path) === tag);
  const catalogue = new Map<string, Message>();
  for (const entries of await Promise.all(files.map(([, load]) => load()))) {
    for (const [key, entry] of Object.entries(entries)) catalogue.set(key, entry.text);
  }
  return catalogue;
}
