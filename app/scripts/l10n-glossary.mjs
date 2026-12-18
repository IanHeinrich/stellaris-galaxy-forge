// The game's own words for the terms the app's English uses, so a translation says what the
// player reads in Stellaris. The install's localisation files are not YAML: see
// docs/game-data-notes.md, "Localisation".
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { FOLDERS } from "./l10n-languages.mjs";

const MAX_WORDS = 4;
const MAX_TRANSLATIONS = 3;
const MAX_TRANSLATION_LENGTH = 60;
const MIN_SINGLE_WORD = 3;
const LISTED_KEYS = 3;
const SKIPPED_FOLDERS = new Set(["random_names"]);
const REPLACE_FOLDER = "replace";
const WORD = /[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu;
const PLACEHOLDER = /\{[A-Za-z0-9_]+\}/g;
// Function words are in the game's list as UI labels, and every sentence of ours has them.
const STOP_WORDS = new Set(
  "the and are for from into with your you not this that its has was but can all any off out per via".split(
    " ",
  ),
);

/** Every key and text in a game localisation file, each text from the first quote to the last. */
export function parseLocalisation(text) {
  const entries = [];
  for (const line of text.replace(/^\uFEFF/, "").split(/\r?\n/)) {
    const first = line.indexOf('"');
    const last = line.lastIndexOf('"');
    if (first < 0 || last <= first) continue;
    const head = /^\s*([^\s:#]+):\d*\s*$/.exec(line.slice(0, first));
    if (head) entries.push([head[1], line.slice(first + 1, last)]);
  }
  return entries;
}

/**
 * A game text without its colour and icon markup, in the plain one of its grammatical variants
 * (`Солнце|||gen:Солнца`, `Тина&!fem`), or null when it holds more than words.
 */
export function cleanText(text) {
  const plain = text
    .split("|||")[0]
    .replace(/&![\w,]+/g, "")
    .replace(/§./g, "")
    .replace(/£[^£]*£/g, "")
    .replace(/\s+/g, " ")
    .trim();
  return plain === "" || /[$[\]{}\\]/.test(plain) ? null : plain;
}

/** A text in lower case with straight apostrophes and no possessive, as terms are looked up. */
function lowered(text) {
  return text.toLowerCase().replace(/’/g, "'").replace(/'s\b/g, "");
}

/** The words of a text, lower case, in the form a term is looked up by. */
export function wordsOf(text) {
  return lowered(text).match(WORD) ?? [];
}

/** A game text as a term of one to four words and nothing else, as its lookup form, or null. */
function termOf(text) {
  const plain = cleanText(text);
  if (plain === null) return null;
  const words = wordsOf(plain);
  if (words.length === 0 || words.length > MAX_WORDS) return null;
  if (words.join(" ") !== lowered(plain)) return null;
  if (words.some((w) => /^\d+$/.test(w))) return null;
  if (words.length === 1 && (words[0].length < MIN_SINGLE_WORD || STOP_WORDS.has(words[0]))) {
    return null;
  }
  return { lookup: words.join(" "), display: plain };
}

/** The forms a run of words may be listed under: as written, and with a plural `s` dropped. */
function lookups(words) {
  const last = words[words.length - 1];
  const forms = [words.join(" ")];
  if (last.length > MIN_SINGLE_WORD + 1 && last.endsWith("s")) {
    forms.push([...words.slice(0, -1), last.slice(0, -1)].join(" "));
  }
  return forms;
}

function textsOf(message) {
  return typeof message === "string" ? [message] : Object.values(message);
}

/** The words of each of `message`'s texts, with its placeholders left out. */
function wordRuns(message) {
  return textsOf(message).map((text) => wordsOf(text.replace(PLACEHOLDER, " ")));
}

/** Every lookup form of every run of up to four words in the messages. */
function candidates(messages) {
  const found = new Set();
  for (const message of Object.values(messages)) {
    for (const words of wordRuns(message)) {
      for (let i = 0; i < words.length; i++) {
        for (let n = 1; n <= MAX_WORDS && i + n <= words.length; n++) {
          for (const form of lookups(words.slice(i, i + n))) found.add(form);
        }
      }
    }
  }
  return found;
}

/** The `.yml` files under `dir`, `replace/` last so its keys win, `random_names/` left out. */
export function localisationFiles(dir) {
  const normal = [];
  const replacing = [];
  const walk = (folder, inReplace) => {
    for (const entry of readdirSync(folder, { withFileTypes: true }).sort((a, b) =>
      a.name < b.name ? -1 : 1,
    )) {
      const path = join(folder, entry.name);
      if (entry.isDirectory()) {
        if (!SKIPPED_FOLDERS.has(entry.name))
          walk(path, inReplace || entry.name === REPLACE_FOLDER);
      } else if (entry.name.endsWith(".yml")) {
        (inReplace ? replacing : normal).push(path);
      }
    }
  };
  walk(dir, false);
  return [...normal, ...replacing];
}

/** Each of the game's keys and texts in a language's folder, in the order the game applies them. */
function* gameEntries(dir) {
  for (const file of localisationFiles(dir)) yield* parseLocalisation(readFileSync(file, "utf8"));
}

/**
 * The game's terms that `messages` use: lookup form to its English as the game writes it and
 * its translations in `targetDir`, with how many game keys give each.
 */
export function gameTerms(messages, englishDir, targetDir) {
  const wanted = candidates(messages);
  const byKey = new Map();
  for (const [key, text] of gameEntries(englishDir)) {
    const term = termOf(text);
    if (term !== null && wanted.has(term.lookup)) byKey.set(key, term);
    else byKey.delete(key);
  }
  const terms = new Map();
  for (const [key, text] of gameEntries(targetDir)) {
    const term = byKey.get(key);
    const plain = term && cleanText(text);
    if (!plain || plain.length > MAX_TRANSLATION_LENGTH) continue;
    const found = terms.get(term.lookup) ?? { english: new Map(), translations: new Map() };
    found.english.set(term.display, (found.english.get(term.display) ?? 0) + 1);
    found.translations.set(plain, (found.translations.get(plain) ?? 0) + 1);
    terms.set(term.lookup, found);
  }
  return terms;
}

function mostCommon(counts) {
  const merged = new Map();
  for (const [text, n] of counts) {
    const key = text.toLowerCase();
    const seen = merged.get(key) ?? { total: 0, best: text, bestN: 0 };
    seen.total += n;
    if (n > seen.bestN) Object.assign(seen, { best: text, bestN: n });
    merged.set(key, seen);
  }
  return [...merged.values()]
    .sort((a, b) => b.total - a.total || (a.best < b.best ? -1 : 1))
    .map((seen) => seen.best);
}

/**
 * Each term of `terms` that `messages` use, with the keys of the messages it appears in. A
 * term of several words wins over the words inside it, and a plural matches its singular.
 */
export function glossary(messages, terms) {
  const used = new Map();
  for (const [key, message] of Object.entries(messages)) {
    for (const words of wordRuns(message)) {
      for (let i = 0; i < words.length;) {
        let matched = 0;
        for (let n = Math.min(MAX_WORDS, words.length - i); n >= 1 && !matched; n--) {
          const form = lookups(words.slice(i, i + n)).find((f) => terms.has(f));
          if (form !== undefined) {
            matched = n;
            if (!used.has(form)) used.set(form, new Set());
            used.get(form).add(key);
          }
        }
        i += matched || 1;
      }
    }
  }
  return [...used]
    .map(([form, keys]) => {
      const { english, translations } = terms.get(form);
      return {
        term: mostCommon(english)[0],
        translations: mostCommon(translations).slice(0, MAX_TRANSLATIONS),
        keys: [...keys].sort(),
      };
    })
    .sort((a, b) => (a.term.toLowerCase() < b.term.toLowerCase() ? -1 : 1));
}

/** Term to { game, keys }, the shape `glossary --json` prints. */
export function glossaryJson(entries) {
  return Object.fromEntries(entries.map((e) => [e.term, { game: e.translations, keys: e.keys }]));
}

/** The list `glossary` prints: a line per term with the game's words and the keys using it. */
export function formatGlossary(entries) {
  return entries
    .map((e) => {
      const more = e.keys.length - LISTED_KEYS;
      const keys = e.keys.slice(0, LISTED_KEYS).join(", ") + (more > 0 ? ` +${more}` : "");
      return `${e.term} → ${e.translations.join(" | ")}   [${keys}]\n`;
    })
    .join("");
}

/** The folder of `tag`'s localisation in the install at `install`, or null for an unknown tag. */
export function localisationDir(install, tag) {
  const folder = tag === "en" ? "english" : FOLDERS[tag];
  return folder === undefined ? null : join(install, "localisation", folder);
}
