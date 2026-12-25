import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, sep } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { fingerprint } from "../../../scripts/l10n-status.mjs";
import { main } from "../../../scripts/l10n.mjs";

const MOONS = { one: "{n} moon", other: "{n} moons" };

describe("the apply command", () => {
  let dir: string;
  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "l10n-"));
    for (const tag of ["en", "de"]) mkdirSync(join(dir, tag));
    put("en/a.json", { "a.open": "Open {name}", "a.moons": MOONS, "a.save": "Save" });
    put("en/b.json", { "b.close": "Close" });
    put("de/a.json", {
      "a.save": { text: "Speichern", from: "00000000" },
      "a.gone": { text: "Weg", from: "00000000" },
    });
  });
  afterEach(() => rmSync(dir, { recursive: true, force: true }));

  function put(path: string, value: unknown) {
    writeFileSync(join(dir, path), JSON.stringify(value));
  }
  const read = (path: string) => JSON.parse(readFileSync(join(dir, path), "utf8")) as unknown;

  function apply(tag: string, lines: unknown, ...flags: string[]) {
    put("lines.json", lines);
    let err = "";
    let formatted: string[] = [];
    const code = main(
      ["apply", tag, join(dir, "lines.json"), ...flags],
      dir,
      { write: () => undefined },
      { write: (text: string) => (err += text) },
      {},
      (paths: string[]) => {
        formatted = paths.map((path) => relative(dir, path).split(sep).join("/")).sort();
      },
    );
    return { code, err, formatted };
  }

  it("writes each line with its fingerprint, in the English order, and drops orphans", () => {
    const moons = { one: "{n} Mond", other: "{n} Monde" };
    const { code, formatted } = apply("de", { "a.moons": moons, "a.open": "{name} öffnen" });
    expect(code).toBe(0);
    expect(formatted).toEqual(["de/a.json"]);
    expect(Object.entries(read("de/a.json") as object)).toEqual([
      ["a.open", { text: "{name} öffnen", from: fingerprint("Open {name}") }],
      ["a.moons", { text: moons, from: fingerprint(MOONS) }],
      ["a.save", { text: "Speichern", from: "00000000" }],
    ]);
    expect(existsSync(join(dir, "de/b.json"))).toBe(false);
  });

  it("starts a language, marked as translated by machine when asked", () => {
    const { code, formatted } = apply("ja", { "b.close": "閉じる" }, "--machine");
    expect(code).toBe(0);
    expect(formatted).toEqual(["ja/_meta.json", "ja/b.json"]);
    expect(read("ja/b.json")).toEqual({
      "b.close": { text: "閉じる", from: fingerprint("Close") },
    });
    expect(read("ja/_meta.json")).toEqual({ machineTranslated: true });
  });

  it("writes nothing when a line is wrong, and says which", () => {
    const { code, err, formatted } = apply("de", {
      "a.open": "Öffnen",
      "a.nope": "x",
      "b.close": "Zu",
    });
    expect(code).toBe(1);
    expect(formatted).toEqual([]);
    expect(err).toBe(
      "nothing written:\n" +
        "  a.open has placeholders {} where the English has {name}\n" +
        "  a.nope has no English\n",
    );
    expect(existsSync(join(dir, "de/b.json"))).toBe(false);
  });
});
