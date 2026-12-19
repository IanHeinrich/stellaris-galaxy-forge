import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { readTree } from "../../test/files";
import { ENGLISH_TAG, fits } from "./catalogue";
import { ENGLISH } from "./english";
import type { Message } from "./format";
import { formatLocale, messageText, msg, onTextChange, showText, t } from "./index";
import { PSEUDO } from "./pseudo";

afterEach(() => showText(ENGLISH_TAG, null));

describe("t", () => {
  it("reads the English files", () => {
    expect(t("chrome.file.open")).toBe("Open…");
    expect(t("chrome.edit.undo_named", { edit: "Renamed Sol" })).toBe("Undo Renamed Sol");
  });

  it("falls back to English key by key where a translation has no line", () => {
    showText("de", new Map([["chrome.file.open", "Öffnen…"]]));
    expect(t("chrome.file.open")).toBe("Öffnen…");
    expect(t("chrome.file.save")).toBe("Save");
    expect(formatLocale()).toBe("de");
  });

  it("keeps the English for a line whose placeholders or shape no longer match it", () => {
    expect(fits("chrome.edit.undo_named", "{edit} zurücknehmen")).toBe(true);
    expect(fits("chrome.edit.undo_named", "Zurücknehmen")).toBe(false);
    expect(fits("chrome.file.open", { other: "Öffnen…" })).toBe(false);
    expect(fits("chrome.file.gone", "Weg")).toBe(false);
  });

  it("throws in a test for a placeholder with no argument, in an argument too", () => {
    expect(() => t("chrome.edit.undo_named")).toThrow("{edit} in chrome.edit.undo_named");
    const list = msg("core.text", {
      text: { join: "and", items: ["Sol", msg("core.sentence")] },
    });
    expect(() => messageText(list)).toThrow("{text} in core.sentence");
    expect(t("edits.editor.args_hint")).toContain("{file}");
  });

  it("formats a message given as an argument in the same language", () => {
    showText("de", new Map([["chrome.language.title", "Sprache"]]));
    expect(t("chrome.language.same_as_stellaris", { language: msg("chrome.language.title") })).toBe(
      "Same as Stellaris (Sprache)",
    );
  });

  it("accents and pads every message in the pseudo locale, placeholders kept", () => {
    showText(PSEUDO, null);
    expect(t("chrome.edit.undo_named", { edit: "Renamed Sol" })).toBe("[Ûñðö Renamed Sol~~~~~]");
    expect(formatLocale()).toBe(ENGLISH_TAG);
  });

  it("tells its listeners when the text shown changes", () => {
    let told = 0;
    const stop = onTextChange(() => told++);
    showText("de", new Map());
    stop();
    showText(ENGLISH_TAG, null);
    expect(told).toBe(1);
  });
});

describe("the English files", () => {
  const files = readTree(join(import.meta.dirname, "../../locales/en"), (path) =>
    path.endsWith(".json"),
  );

  it("are each read in, and every key starts with its file's area", () => {
    const keys: string[] = [];
    for (const [file, text] of Object.entries(files)) {
      const area = file.replace(/\.json$/, "");
      for (const key of Object.keys(JSON.parse(text) as object)) {
        expect(key.startsWith(`${area}.`), `${key} in ${file}`).toBe(true);
        keys.push(key);
      }
    }
    expect(keys.sort()).toEqual(Object.keys(ENGLISH).sort());
  });

  it("hold no message that starts or ends where another has to join it", () => {
    const joining = Object.entries<Message>(ENGLISH).filter(([, message]) =>
      (typeof message === "string" ? [message] : Object.values(message)).some((text) =>
        /^[\s,]|[\s,]$/.test(text),
      ),
    );
    expect(joining).toEqual([]);
  });

  // Reads every source file, which is slow beside the rest of the suite.
  it("hold no key that the app and the crates never name", { timeout: 30_000 }, () => {
    const root = join(import.meta.dirname, "../../../..");
    const inTests = /(^|\/)(tests?|generated)\/|\.test\.|[fF]ixture|Harness/;
    const sources = ["app/src", "app/src-tauri/src", "crates"].flatMap((folder) =>
      Object.values(
        readTree(join(root, folder), (path) => /\.(tsx?|rs)$/.test(path) && !inTests.test(path)),
      ),
    );
    const named = new Set(
      sources.flatMap((source) =>
        [...source.matchAll(/"([a-z]+\.[a-z0-9_.]+)"/gi)].map((m) => m[1]),
      ),
    );
    expect(Object.keys(ENGLISH).filter((key) => !named.has(key))).toEqual([]);
  });
});
