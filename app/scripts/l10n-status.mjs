// What each translation under app/src/locales lacks: keys it is missing, lines whose English
// changed since they were translated, keys English no longer has, and lines that can't work.
// `bash scripts/l10n.sh` runs it; app/src/lib/i18n/status.test.ts tests it.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

export const LOCALES_DIR = join(dirname(fileURLToPath(import.meta.url)), "../src/locales");
const ENGLISH = "en";
const META = "_meta.json";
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

function placeholders(message) {
  const texts = typeof message === "string" ? [message] : Object.values(message);
  const names = new Set();
  for (const text of texts) for (const m of String(text).matchAll(PLACEHOLDER)) names.add(m[1]);
  return [...names].sort();
}

function isPlural(message) {
  return typeof message === "object" && message !== null && !Array.isArray(message);
}

/** Why the translated `entry` can't stand in for `english` in `tag`, or null when it can. */
function problemOf(tag, english, entry) {
  if (!isPlural(entry) || !("text" in entry) || typeof entry.from !== "string") {
    return 'is not { "text": ..., "from": ... }';
  }
  const { text } = entry;
  if (isPlural(english) !== isPlural(text)) {
    return isPlural(english) ? "should be a plural message" : "should not be a plural message";
  }
  if (isPlural(text)) {
    const needed = new Intl.PluralRules(tag).resolvedOptions().pluralCategories;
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

/** What the translation `entries` into `tag` lacks against `english`, each list in key order. */
export function checkLocale(tag, english, entries) {
  const result = { tag, missing: [], stale: [], orphaned: [], broken: [] };
  for (const key of Object.keys(english).sort()) {
    const entry = entries[key];
    if (entry === undefined) {
      result.missing.push(key);
      continue;
    }
    const problem = problemOf(tag, english[key], entry);
    if (problem !== null) result.broken.push({ key, problem });
    else if (entry.from !== fingerprint(english[key])) result.stale.push(key);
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

/** Whether a translation still needs work before a release: missing, stale or broken lines. */
export function needsWork(result) {
  return result.missing.length + result.stale.length + result.broken.length > 0;
}

/** The report `status` prints: a line per language, then its keys under each heading. */
export function formatReport(results) {
  if (results.length === 0) return "No translations yet: the app's text is English only.\n";
  const lines = [];
  for (const r of results) {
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
    for (const { key, problem } of r.broken) lines.push(`  broken: ${key} ${problem}`);
  }
  return `${lines.join("\n")}\n`;
}

const USAGE = `usage: scripts/l10n.sh <command>

  status [--check]   list each language's missing, stale, orphaned and broken keys;
                     with --check, exit 1 while any language has missing, stale or
                     broken keys
  fingerprint <key>  print the "from" fingerprint of that key's English
`;

/** Runs the command in `args` against `dir`; returns the exit code. */
export function main(args, dir = LOCALES_DIR, out = process.stdout, err = process.stderr) {
  const [command, ...rest] = args;
  if (command === "status" && rest.every((a) => a === "--check")) {
    const results = status(readLocales(dir));
    out.write(formatReport(results));
    return rest.includes("--check") && results.some(needsWork) ? 1 : 0;
  }
  if (command === "fingerprint" && rest.length === 1) {
    const english = readLocales(dir)[ENGLISH] ?? {};
    if (!(rest[0] in english)) {
      err.write(`no English message has the key ${rest[0]}\n`);
      return 1;
    }
    out.write(`${fingerprint(english[rest[0]])}\n`);
    return 0;
  }
  err.write(USAGE);
  return 2;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = main(process.argv.slice(2));
}
