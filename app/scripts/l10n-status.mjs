// What each translation under app/src/locales lacks: keys it is missing, lines whose English
// changed since they were translated, keys English no longer has, and lines that can't work.
// l10n.mjs runs it; app/src/lib/i18n/status.test.ts tests it.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const LOCALES_DIR = join(dirname(fileURLToPath(import.meta.url)), "../src/locales");
export const ENGLISH = "en";
export const META = "_meta.json";
const PLACEHOLDER = /\{([A-Za-z0-9_]+)\}/g;

/** A message as one string: a plural message as JSON with its categories in order. */
export function canonical(message) {
  if (typeof message === "string") return message;
  const sorted = Object.fromEntries(
    Object.keys(message)
      .sort()
      .map((k) => [k, message[k]]),
  );
  return JSON.stringify(sorted);
}

/** The first 8 hex digits of the SHA-256 of an English message, as a translation's `from`. */
export function fingerprint(message) {
  return createHash("sha256").update(canonical(message), "utf8").digest("hex").slice(0, 8);
}

/** Every key's entry in each locale folder under `dir`, by tag; `_meta.json` left out. */
export function readLocales(dir = LOCALES_DIR) {
  const locales = {};
  for (const folder of readdirSync(dir, { withFileTypes: true })) {
    if (!folder.isDirectory()) continue;
    const entries = {};
    for (const file of readdirSync(join(dir, folder.name))) {
      if (!file.endsWith(".json") || file === META) continue;
      Object.assign(entries, JSON.parse(readFileSync(join(dir, folder.name, file), "utf8")));
    }
    locales[folder.name] = entries;
  }
  return locales;
}

/** The `type` of a plural message that says a place in a row, as `lib/i18n/format.ts` reads it. */
const ORDINAL = "ordinal";

function placeholders(message) {
  const texts = typeof message === "string" ? [message] : Object.values(message);
  const names = new Set();
  for (const text of texts) for (const m of String(text).matchAll(PLACEHOLDER)) names.add(m[1]);
  return [...names].sort();
}

function isPlural(message) {
  return typeof message === "object" && message !== null && !Array.isArray(message);
}

function isEntry(entry) {
  return isPlural(entry) && "text" in entry && typeof entry.from === "string";
}

/** Why the translation `text` can't stand in for `english` in `tag`, or null when it can. */
export function problemOf(tag, english, text) {
  if (isPlural(english) !== isPlural(text)) {
    return isPlural(english) ? "should be a plural message" : "should not be a plural message";
  }
  if (isPlural(text)) {
    const ordinal = english.type === ORDINAL;
    if (english.type !== text.type) {
      return ordinal ? 'lacks "type": "ordinal"' : "should have no type";
    }
    const rules = new Intl.PluralRules(tag, { type: ordinal ? "ordinal" : "cardinal" });
    const needed = rules.resolvedOptions().pluralCategories;
    const lacking = needed.filter((category) => typeof text[category] !== "string");
    if (lacking.length > 0) return `lacks the plural forms ${lacking.join(", ")}`;
  } else if (typeof text !== "string") {
    return "text is not a string";
  }
  const want = placeholders(english).join(", ");
  const have = placeholders(text).join(", ");
  if (want !== have) return `has placeholders {${have}} where the English has {${want}}`;
  return null;
}

/**
 * What the translation `entries` into `tag` lacks against `english`, each list in key order. A
 * line whose English changed is stale and nothing else, so a change to the English never breaks
 * a translation that was right when it was made.
 */
export function checkLocale(tag, english, entries) {
  const result = { tag, missing: [], stale: [], orphaned: [], broken: [] };
  for (const key of Object.keys(english).sort()) {
    const entry = entries[key];
    if (entry === undefined) {
      result.missing.push(key);
      continue;
    }
    if (!isEntry(entry)) {
      result.broken.push({ key, problem: 'is not { "text": ..., "from": ... }' });
      continue;
    }
    if (entry.from !== fingerprint(english[key])) {
      result.stale.push(key);
      continue;
    }
    const problem = problemOf(tag, english[key], entry.text);
    if (problem !== null) result.broken.push({ key, problem });
  }
  result.orphaned = Object.keys(entries)
    .filter((key) => !(key in english))
    .sort();
  return result;
}

/** Each translation's check, by tag; English is the source and has none. */
export function status(locales) {
  const english = locales[ENGLISH] ?? {};
  return Object.keys(locales)
    .filter((tag) => tag !== ENGLISH)
    .sort()
    .map((tag) => checkLocale(tag, english, locales[tag]));
}

/**
 * Whether a translation still needs work before a release: missing, stale or broken lines.
 * A broken line is a bug wherever it lands, so `brokenOnly` counts those alone.
 */
export function needsWork(result, brokenOnly = false) {
  const open = brokenOnly ? 0 : result.missing.length + result.stale.length;
  return open + result.broken.length > 0;
}

/** The report `status` prints: a line per language, then its keys under each heading. */
export function formatReport(results, brokenOnly = false) {
  if (results.length === 0) return "No translations yet: the app's text is English only.\n";
  const lines = [];
  for (const r of results) {
    if (brokenOnly) {
      lines.push(`${r.tag}: ${r.broken.length} broken`);
    } else {
      lines.push(
        `${r.tag}: ${r.missing.length} missing, ${r.stale.length} stale, ` +
          `${r.orphaned.length} orphaned, ${r.broken.length} broken`,
      );
      for (const [heading, keys] of [
        ["missing", r.missing],
        ["stale", r.stale],
        ["orphaned", r.orphaned],
      ]) {
        for (const key of keys) lines.push(`  ${heading}: ${key}`);
      }
    }
    for (const { key, problem } of r.broken) lines.push(`  broken: ${key} ${problem}`);
  }
  return `${lines.join("\n")}\n`;
}
