// The commands behind `bash scripts/l10n.sh`; app/src/lib/i18n has their tests.
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import process from "node:process";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { applyLines, problemsOf } from "./l10n-apply.mjs";
import {
  formatGlossary,
  gameTerms,
  glossary,
  glossaryJson,
  localisationDir,
} from "./l10n-glossary.mjs";
import { FOLDERS } from "./l10n-languages.mjs";
import {
  ENGLISH,
  fingerprint,
  formatReport,
  LOCALES_DIR,
  needsWork,
  readLocales,
  status,
} from "./l10n-status.mjs";
import { formatTodo, todoOf } from "./l10n-todo.mjs";

const USAGE = `usage: scripts/l10n.sh <command>

  status [--check] [--broken-only]
                     list each language's missing, stale, orphaned and broken keys;
                     with --check, exit 1 while any language has missing, stale or
                     broken keys; with --broken-only, report and check broken lines
                     alone, which are bugs whenever they land
  fingerprint <key>  print the "from" fingerprint of that key's English
  todo <tag> [--json]
                     list the keys a language is missing or has gone stale on, each
                     with its English and, if stale, its current translation. A
                     language with no folder yet is missing every key.
  glossary <tag> [--install <path>] [--all] [--json]
                     list the game's terms the English of those keys uses, with the
                     game's own words for them in that language, and the keys that
                     use each. --all takes every key instead. <path> is the Stellaris
                     install, SGF_STELLARIS_DIR when left out.
  apply <tag> <file> [--machine]
                     write a translator's lines into the language's files with their
                     fingerprints. <file> is JSON: each key with its translated text,
                     or its plural forms. Nothing is written if a line is wrong.
                     --machine marks the language as translated by machine.

<tag> is a language tag from app/src/lib/i18n/languages.ts: ${Object.keys(FOLDERS).join(", ")}.
`;

const OPTIONS = {
  check: { type: "boolean" },
  "broken-only": { type: "boolean" },
  json: { type: "boolean" },
  all: { type: "boolean" },
  install: { type: "string" },
  machine: { type: "boolean" },
};

/** The messages `glossary` reads: those `todo` lists, or every English key with `--all`. */
function glossaryMessages(english, todo, all) {
  return all ? english : Object.fromEntries(Object.entries(todo).map(([k, v]) => [k, v.english]));
}

function runGlossary(tag, flags, locales, out, err, env) {
  const install = flags.install ?? env.SGF_STELLARIS_DIR;
  if (!install) {
    err.write(
      "glossary needs the Stellaris install: pass --install <path> or set SGF_STELLARIS_DIR\n",
    );
    return 2;
  }
  const englishDir = localisationDir(install, ENGLISH);
  const targetDir = localisationDir(install, tag);
  for (const dir of [englishDir, targetDir]) {
    if (!existsSync(dir)) {
      err.write(`no localisation folder at ${dir}\n`);
      return 1;
    }
  }
  const english = locales[ENGLISH] ?? {};
  const todo = todoOf(tag, english, locales[tag] ?? {});
  const messages = glossaryMessages(english, todo, flags.all);
  const entries =
    Object.keys(messages).length === 0
      ? []
      : glossary(messages, gameTerms(messages, englishDir, targetDir));
  out.write(
    flags.json ? `${JSON.stringify(glossaryJson(entries), null, 2)}\n` : formatGlossary(entries),
  );
  return 0;
}

function runApply(tag, file, machine, dir, out, err, format) {
  const lines = JSON.parse(readFileSync(file, "utf8"));
  const problems = problemsOf(tag, readLocales(dir)[ENGLISH] ?? {}, lines);
  if (problems.length > 0) {
    err.write(`nothing written:\n${problems.map((p) => `  ${p}\n`).join("")}`);
    return 1;
  }
  applyLines(dir, tag, lines, machine, format);
  out.write(`${tag}: wrote ${Object.keys(lines).length} lines\n`);
  return 0;
}

/** Runs the command in `args` against the locales in `dir`; returns the exit code. */
export function main(
  args,
  dir = LOCALES_DIR,
  out = process.stdout,
  err = process.stderr,
  env = process.env,
  format = undefined,
) {
  let parsed;
  try {
    parsed = parseArgs({ args, options: OPTIONS, allowPositionals: true });
  } catch {
    err.write(USAGE);
    return 2;
  }
  const [command, ...rest] = parsed.positionals;
  const flags = parsed.values;
  const only = (...names) => Object.keys(flags).every((name) => names.includes(name));

  if (command === "status" && rest.length === 0 && only("check", "broken-only")) {
    const brokenOnly = flags["broken-only"] === true;
    const results = status(readLocales(dir));
    out.write(formatReport(results, brokenOnly));
    return flags.check && results.some((r) => needsWork(r, brokenOnly)) ? 1 : 0;
  }
  if (command === "fingerprint" && rest.length === 1 && only()) {
    const english = readLocales(dir)[ENGLISH] ?? {};
    if (!(rest[0] in english)) {
      err.write(`no English message has the key ${rest[0]}\n`);
      return 1;
    }
    out.write(`${fingerprint(english[rest[0]])}\n`);
    return 0;
  }
  const operands = { todo: 1, glossary: 1, apply: 2 }[command];
  if (operands !== undefined && rest.length === operands) {
    const tag = rest[0];
    if (!(tag in FOLDERS)) {
      err.write(`${tag} is not a language the app can be translated into\n`);
      err.write(USAGE);
      return 2;
    }
    if (command === "todo" && only("json")) {
      const locales = readLocales(dir);
      const todo = todoOf(tag, locales[ENGLISH] ?? {}, locales[tag] ?? {});
      out.write(flags.json ? `${JSON.stringify(todo, null, 2)}\n` : formatTodo(tag, todo));
      return 0;
    }
    if (command === "apply" && only("machine")) {
      return runApply(tag, rest[1], flags.machine === true, dir, out, err, format);
    }
    if (command === "glossary" && only("install", "all", "json")) {
      return runGlossary(tag, flags, readLocales(dir), out, err, env);
    }
  }
  err.write(USAGE);
  return 2;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = main(process.argv.slice(2));
}
