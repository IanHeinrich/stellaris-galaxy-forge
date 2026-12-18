import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");

import { onTextChange, t } from "../lib/i18n";
import { PSEUDO } from "../lib/i18n/pseudo";
import { stubPrefs } from "../test/prefs";
import { until } from "../test/wait";
import { useLanguageStore } from "./languageStore";

afterEach(() => useLanguageStore.getState().choose(null));

describe("the text the app shows", () => {
  it("switches without a reload when the pick changes it, and tells the map", async () => {
    const stored = stubPrefs();
    const told = vi.fn();
    const stop = onTextChange(told);
    useLanguageStore.getState().choose(PSEUDO);
    await until(() => expect(useLanguageStore.getState().text).toBe(PSEUDO));
    expect(t("chrome.file.save")).toBe("[Šàṽé~~]");
    expect(told).toHaveBeenCalledTimes(1);
    expect(stored.get("sgf.language")).toBe('"pseudo"');

    useLanguageStore.getState().choose(null);
    await until(() => expect(useLanguageStore.getState().text).toBe("en"));
    expect(t("chrome.file.save")).toBe("Save");
    stop();
  });

  it("stays English for a language the app has no text in, while game names follow it", async () => {
    useLanguageStore.getState().choose("japanese");
    expect(useLanguageStore.getState().language).toBe("japanese");
    expect(useLanguageStore.getState().text).toBe("en");
    expect(t("chrome.file.save")).toBe("Save");
  });
});
