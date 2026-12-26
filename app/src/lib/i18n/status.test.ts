import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  checkLocale,
  fingerprint,
  formatReport,
  LOCALES_DIR,
  readLocales,
  status,
} from "../../../scripts/l10n-status.mjs";
import { main } from "../../../scripts/l10n.mjs";

const ENGLISH = {
  "a.open": "Open {name}",
  "a.save": "Save",
  "a.moons": { one: "{n} moon", other: "{n} moons" },
};

const line = (key: keyof typeof ENGLISH, text: unknown) => ({
  text,
  from: fingerprint(ENGLISH[key]),
});

describe("a translation's status", () => {
  it("lists missing, stale and orphaned keys", () => {
    const result = checkLocale("de", ENGLISH, {
      "a.open": line("a.open", "{name} öffnen"),
      "a.save": { text: "Speichern", from: "00000000" },
      "a.gone": { text: "Weg", from: "00000000" },
    });
    expect(result).toEqual({
      tag: "de",
      missing: ["a.moons"],
      stale: ["a.save"],
      orphaned: ["a.gone"],
      broken: [],
    });
  });

  it("fingerprints a plural message whatever order its forms are written in", () => {
    expect(fingerprint({ other: "{n} moons", one: "{n} moon" })).toBe(
      fingerprint(ENGLISH["a.moons"]),
    );
    expect(fingerprint("Save")).toMatch(/^[0-9a-f]{8}$/);
  });

  it("flags placeholders that differ from the English's", () => {
    const result = checkLocale("de", ENGLISH, {
      "a.open": line("a.open", "{nom} öffnen"),
    });
    expect(result.broken).toEqual([
      { key: "a.open", problem: "has placeholders {nom} where the English has {name}" },
    ]);
  });

  it("calls a line whose English changed stale and not broken, whatever the change", () => {
    const result = checkLocale("de", ENGLISH, {
      "a.open": { text: "Öffnen", from: fingerprint("Open") },
      "a.moons": { text: "Monde", from: fingerprint("moons") },
    });
    expect(result.broken).toEqual([]);
    expect(result.stale).toEqual(["a.moons", "a.open"]);
  });

  it("asks a plural message for every form the language's plural rules use", () => {
    const ru = checkLocale("ru", ENGLISH, {
      "a.moons": line("a.moons", { one: "{n} луна", other: "{n} луны" }),
    });
    expect(ru.broken).toEqual([{ key: "a.moons", problem: "lacks the plural forms few, many" }]);

    const ja = checkLocale("ja", ENGLISH, { "a.moons": line("a.moons", { other: "衛星{n}個" }) });
    expect(ja.broken).toEqual([]);
  });

  it("asks an ordinal message for the forms the language's ordinals use, and to say it is one", () => {
    const english = {
      "a.place": { type: "ordinal", one: "{n}st", two: "{n}nd", few: "{n}rd", other: "{n}th" },
    };
    const problems = (tag: string, text: unknown) =>
      checkLocale(tag, english, {
        "a.place": { text, from: fingerprint(english["a.place"]) },
      }).broken.map((b) => b.problem);
    expect(problems("ru", { type: "ordinal", other: "{n}-й" })).toEqual([]);
    expect(problems("fr", { type: "ordinal", other: "{n}e" })).toEqual([
      "lacks the plural forms one",
    ]);
    expect(problems("ru", { other: "{n}-й" })).toEqual(['lacks "type": "ordinal"']);
  });

  it("flags a line not in the translation shape, or plural where the English isn't", () => {
    const result = checkLocale("de", ENGLISH, {
      "a.save": "Speichern",
      "a.open": line("a.open", { one: "{name}", other: "{name}" }),
    });
    expect(result.broken.map((b) => b.problem)).toEqual([
      "should not be a plural message",
      'is not { "text": ..., "from": ... }',
    ]);
  });
});

describe("the status command", () => {
  let dir: string | null = null;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    dir = null;
  });

  function locales(files: Record<string, unknown>): string {
    dir = mkdtempSync(join(tmpdir(), "l10n-"));
    for (const [path, content] of Object.entries(files)) {
      mkdirSync(join(dir, path, ".."), { recursive: true });
      writeFileSync(join(dir, path), JSON.stringify(content));
    }
    return dir;
  }

  function run(args: string[], root: string): { code: number; out: string } {
    let out = "";
    const code = main(args, root, { write: (t: string) => (out += t) }, { write: () => 0 });
    return { code, out };
  }

  it("reads every area file of a folder, and passes --check once nothing is missing or stale", () => {
    const root = locales({
      "en/a.json": { "a.save": "Save" },
      "en/b.json": { "b.open": "Open" },
      "de/a.json": { "a.save": { text: "Speichern", from: fingerprint("Save") } },
      "de/_meta.json": { machineTranslated: true },
    });
    expect(Object.keys(readLocales(root).de)).toEqual(["a.save"]);
    const failing = run(["status", "--check"], root);
    expect(failing.code).toBe(1);
    expect(failing.out).toBe("de: 1 missing, 0 stale, 0 orphaned, 0 broken\n  missing: b.open\n");
    expect(run(["status"], root).code).toBe(0);

    writeFileSync(
      join(root, "de/b.json"),
      JSON.stringify({ "b.open": { text: "Öffnen", from: fingerprint("Open") } }),
    );
    expect(run(["status", "--check"], root).code).toBe(0);
  });

  it("fails --broken-only on broken lines alone, and not on lines that are missing or stale", () => {
    const root = locales({
      "en/a.json": { "a.open": "Open {name}", "a.save": "Save", "a.close": "Close" },
      "de/a.json": {
        "a.open": { text: "{nom} öffnen", from: fingerprint("Open {name}") },
        "a.save": { text: "Speichern", from: "00000000" },
      },
    });
    const broken = run(["status", "--check", "--broken-only"], root);
    expect(broken.code).toBe(1);
    expect(broken.out).toBe(
      "de: 1 broken\n  broken: a.open has placeholders {nom} where the English has {name}\n",
    );

    writeFileSync(
      join(root, "de/a.json"),
      JSON.stringify({ "a.save": { text: "Speichern", from: "00000000" } }),
    );
    expect(run(["status", "--check", "--broken-only"], root)).toEqual({
      code: 0,
      out: "de: 0 broken\n",
    });
    expect(run(["status", "--check"], root).code).toBe(1);
  });

  it("prints a key's fingerprint for a translator", () => {
    const root = locales({ "en/a.json": { "a.save": "Save" } });
    expect(run(["fingerprint", "a.save"], root)).toEqual({
      code: 0,
      out: `${fingerprint("Save")}\n`,
    });
    expect(run(["fingerprint", "a.nope"], root).code).toBe(1);
  });
});

describe("the app's own translations", () => {
  // It reads every language's files, which takes seconds on a busy machine.
  it("have no broken lines", { timeout: 30_000 }, () => {
    const results = status(readLocales(LOCALES_DIR));
    expect(results.flatMap((r) => r.broken)).toEqual([]);
    expect(formatReport(results)).toBeTruthy();
  });
});
