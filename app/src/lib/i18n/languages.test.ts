import { describe, expect, it } from "vitest";
import { chooseLanguage, isLanguagePick, LANGUAGES, systemLanguage } from "./languages";
import { PSEUDO } from "./pseudo";

const withText = (tags: string[]) => (tag: string) => tags.includes(tag);

describe("the language chosen", () => {
  it("is the player's pick, then Stellaris's setting, then the system's, then English", () => {
    const none = withText(["en"]);
    expect(chooseLanguage("german", "russian", ["fr-FR"], none).language).toBe("german");
    expect(chooseLanguage(null, "russian", ["fr-FR"], none).language).toBe("russian");
    expect(chooseLanguage(null, null, ["fr-FR"], none).language).toBe("french");
    expect(chooseLanguage(null, null, ["sv-SE"], none).language).toBe("english");
    expect(chooseLanguage(null, null, [], none).language).toBe("english");
  });

  it("shows app text in the language where the app has it, English otherwise", () => {
    expect(chooseLanguage(null, "russian", [], withText(["en", "ru"])).text).toBe("ru");
    expect(chooseLanguage(null, "russian", [], withText(["en"])).text).toBe("en");
    expect(chooseLanguage(null, "l_klingon", [], withText(["en"]))).toMatchObject({
      language: "l_klingon",
      text: "en",
    });
  });

  it("changes only the app text for the pseudo locale", () => {
    expect(chooseLanguage(PSEUDO, "russian", [], withText(["en", "ru"]))).toMatchObject({
      language: "russian",
      text: PSEUDO,
    });
  });

  it("says where the language followed without a pick came from", () => {
    const none = withText(["en"]);
    expect(chooseLanguage("german", "russian", [], none).automatic).toEqual({
      language: "russian",
      from: "stellaris",
    });
    expect(chooseLanguage(null, null, ["fr"], none).automatic.from).toBe("system");
    expect(chooseLanguage(null, null, ["sv"], none).automatic.from).toBe("default");
  });
});

describe("the system's language", () => {
  it("matches a whole tag first, then the language alone, in the system's order", () => {
    expect(systemLanguage(["pt-BR"])).toBe("braz_por");
    expect(systemLanguage(["pt-PT"])).toBe("braz_por");
    expect(systemLanguage(["zh-CN"])).toBe("simp_chinese");
    expect(systemLanguage(["en-GB"])).toBe("english");
    expect(systemLanguage(["sv-SE", "de-AT", "fr"])).toBe("german");
    expect(systemLanguage(["sv-SE"])).toBeNull();
  });
});

describe("a stored pick", () => {
  it("is a language Stellaris ships, or the pseudo locale in development", () => {
    for (const language of LANGUAGES) expect(isLanguagePick(language.folder)).toBe(true);
    expect(isLanguagePick("l_english")).toBe(false);
    expect(isLanguagePick(3)).toBe(false);
    expect(isLanguagePick(PSEUDO)).toBe(import.meta.env.DEV);
  });
});
