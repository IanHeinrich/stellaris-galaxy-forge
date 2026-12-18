import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { fingerprint } from "../../../scripts/l10n-status.mjs";
import { formatTodo, todoOf } from "../../../scripts/l10n-todo.mjs";
import { main } from "../../../scripts/l10n.mjs";

const ENGLISH = {
  "a.open": "Open {name}",
  "a.save": "Save as…",
  "a.moons": { one: "{n} moon", other: "{n} moons" },
  "a.close": "Close",
};

describe("the keys a translator works on", () => {
  const entries = {
    "a.open": { text: "{name} öffnen", from: fingerprint(ENGLISH["a.open"]) },
    "a.save": { text: "Speichern", from: "00000000" },
    "a.gone": { text: "Weg", from: "00000000" },
  };

  it("lists missing keys with their English and stale keys with their old text too", () => {
    expect(todoOf("de", ENGLISH, entries)).toEqual({
      "a.close": { english: "Close" },
      "a.moons": { english: { one: "{n} moon", other: "{n} moons" } },
      "a.save": { english: "Save as…", current: "Speichern" },
    });
  });

  it("is everything for a language with no translations yet", () => {
    expect(Object.keys(todoOf("ru", ENGLISH, {}))).toEqual([
      "a.close",
      "a.moons",
      "a.open",
      "a.save",
    ]);
  });

  it("prints a plural message as JSON and says when there is nothing to do", () => {
    expect(formatTodo("de", todoOf("de", ENGLISH, entries))).toBe(
      [
        "de: 2 missing, 1 stale",
        "a.close",
        "  English: Close",
        "a.moons",
        '  English: {"one":"{n} moon","other":"{n} moons"}',
        "a.save",
        "  English: Save as…",
        "  Current: Speichern",
        "",
      ].join("\n"),
    );
    expect(formatTodo("de", {})).toBe("de: nothing to translate\n");
  });
});

describe("the todo command", () => {
  let dir: string | null = null;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    dir = null;
  });

  function run(args: string[]): { code: number; out: string; err: string } {
    dir = mkdtempSync(join(tmpdir(), "l10n-"));
    mkdirSync(join(dir, "en"));
    writeFileSync(join(dir, "en/a.json"), JSON.stringify({ "a.save": "Save", "a.close": "Close" }));
    mkdirSync(join(dir, "de"));
    writeFileSync(
      join(dir, "de/a.json"),
      JSON.stringify({ "a.save": { text: "Speichern", from: "00000000" } }),
    );
    let out = "";
    let err = "";
    const code = main(
      args,
      dir,
      { write: (t: string) => (out += t) },
      { write: (t: string) => (err += t) },
    );
    return { code, out, err };
  }

  it("prints the keys as JSON, keyed by name", () => {
    const { code, out } = run(["todo", "de", "--json"]);
    expect(code).toBe(0);
    expect(JSON.parse(out)).toEqual({
      "a.close": { english: "Close" },
      "a.save": { english: "Save", current: "Speichern" },
    });
  });

  it("lists every key for a language that has no folder yet", () => {
    const { code, out } = run(["todo", "ru"]);
    expect(code).toBe(0);
    expect(out.startsWith("ru: 2 missing, 0 stale\n")).toBe(true);
  });

  it("refuses a tag the app has no language for", () => {
    const { code, err } = run(["todo", "xx"]);
    expect(code).toBe(2);
    expect(err).toContain("xx is not a language");
  });
});
