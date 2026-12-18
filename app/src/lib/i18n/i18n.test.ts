import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { readTree } from "../../test/files";
import { ENGLISH_TAG, fits } from "./catalogue";
import { ENGLISH } from "./english";
import { formatLocale, msg, onTextChange, showText, t } from "./index";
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
});
