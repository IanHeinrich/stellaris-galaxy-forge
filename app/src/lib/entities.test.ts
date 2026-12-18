import { afterEach, describe, expect, it } from "vitest";
import { kindWords } from "./entities";
import { showText } from "./i18n";
import { ENGLISH_TAG } from "./i18n/catalogue";

describe("what a page calls an entity's kind", () => {
  afterEach(() => showText(ENGLISH_TAG, null));

  it("is the kind's words in the language shown", () => {
    expect(kindWords("pop_group")).toBe("pop group");
    showText("de", new Map([["entity.kind.pop_group", "Pop-Gruppe"]]));
    expect(kindWords("pop_group")).toBe("Pop-Gruppe");
  });
});
