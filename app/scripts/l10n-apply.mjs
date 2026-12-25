// Writes a translator's lines into a language's files, each with the fingerprint of the English
// it was translated from, so nobody works fingerprints out by hand.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import process from "node:process";
import { ENGLISH, fingerprint, META, problemOf } from "./l10n-status.mjs";

/** What is wrong with each of `lines` as a translation of `english` into `tag`, a line each. */
export function problemsOf(tag, english, lines) {
  return Object.entries(lines).flatMap(([key, text]) => {
    const problem = key in english ? problemOf(tag, english[key], text) : "has no English";
    return problem === null ? [] : [`${key} ${problem}`];
  });
}

function readJson(path) {
  return existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : {};
}

function prettierWrite(paths) {
  // Required here, not imported, because the other commands run without node_modules in CI.
  const prettier = createRequire(import.meta.url).resolve("prettier/bin/prettier.cjs");
  execFileSync(process.execPath, [prettier, "--write", "--log-level", "warn", ...paths]);
}

/**
 * Writes `lines` (key to text) into `tag`'s files under `dir`, over the lines they already
 * hold. A file keeps the order of the English one, and drops lines the English no longer has.
 * `format` is then given the paths written.
 */
export function applyLines(dir, tag, lines, machine, format = prettierWrite) {
  const folder = join(dir, tag);
  mkdirSync(folder, { recursive: true });
  const written = [];
  const save = (path, value) => {
    writeFileSync(path, JSON.stringify(value, null, 2));
    written.push(path);
  };
  if (machine) save(join(folder, META), { machineTranslated: true });
  const areas = readdirSync(join(dir, ENGLISH)).filter((f) => f.endsWith(".json") && f !== META);
  for (const file of readdirSync(folder)) {
    if (file.endsWith(".json") && file !== META && !areas.includes(file))
      rmSync(join(folder, file));
  }
  for (const file of areas) {
    const english = readJson(join(dir, ENGLISH, file));
    const path = join(folder, file);
    const old = readJson(path);
    const entries = {};
    for (const key of Object.keys(english)) {
      if (key in lines) entries[key] = { text: lines[key], from: fingerprint(english[key]) };
      else if (key in old) entries[key] = old[key];
    }
    if (Object.keys(entries).length > 0) save(path, entries);
    else rmSync(path, { force: true });
  }
  format(written);
}
