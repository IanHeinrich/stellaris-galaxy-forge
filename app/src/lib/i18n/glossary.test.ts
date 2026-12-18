import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
  cleanText,
  formatGlossary,
  gameTerms,
  glossary,
  localisationFiles,
  parseLocalisation,
} from "../../../scripts/l10n-glossary.mjs";
import { FOLDERS } from "../../../scripts/l10n-languages.mjs";
import { main } from "../../../scripts/l10n.mjs";
import { LANGUAGES } from "./languages";

const BOM = "\uFEFF";

describe("a game localisation file", () => {
  it("reads each text from the first quote to the last, whatever quotes it holds", () => {
    const text = [
      `${BOM}l_english:`,
      ` # a comment`,
      ` dyson:0 "Dyson Sphere"`,
      ` quoted: "the "§HGhost Signal§!," it was called"  # trailing`,
      ` bare "not an entry"`,
      ``,
    ].join("\r\n");
    expect(parseLocalisation(text)).toEqual([
      ["dyson", "Dyson Sphere"],
      ["quoted", 'the "§HGhost Signal§!," it was called'],
    ]);
  });

  it("strips colour and icon markup, and refuses texts with references or placeholders", () => {
    expect(cleanText("£energy£ §YEnergy§! Credits")).toBe("Energy Credits");
    expect(cleanText("Солнце|||gen:Солнца")).toBe("Солнце");
    expect(cleanText("Тина&!fem")).toBe("Тина");
    expect(cleanText("$pc_g_star$")).toBeNull();
    expect(cleanText("[Root.GetName] Prime")).toBeNull();
    expect(cleanText("£energy£")).toBeNull();
  });
});

describe("the glossary", () => {
  let dir: string | null = null;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
    dir = null;
  });

  function install(files: Record<string, string[]>): string {
    dir = mkdtempSync(join(tmpdir(), "l10n-install-"));
    for (const [path, lines] of Object.entries(files)) {
      mkdirSync(join(dir, "localisation", path, ".."), { recursive: true });
      writeFileSync(join(dir, "localisation", path), `${BOM}${lines.join("\n")}\n`);
    }
    return dir;
  }

  const GAME = {
    "english/terms_l_english.yml": [
      "l_english:",
      ' dyson:0 "Dyson Sphere"',
      ' giant:0 "Gas Giant"',
      ' lane:0 "Hyperlane"',
      ' fallen:0 "§HFallen Empire§!"',
      ' sentence:0 "Build a Dyson Sphere around the star, then wait"',
      ' pct:0 "$VALUE$ Credits"',
      ' the:0 "The"',
      ' stale:0 "Old word"',
    ],
    "english/replace/over_l_english.yml": ["l_english:", ' stale:0 "Hyperlane"'],
    "english/random_names/names_l_english.yml": ["l_english:", ' name:0 "Hyperlane"'],
    "russian/terms_l_russian.yml": [
      "l_russian:",
      ' dyson:0 "Сфера Дайсона"',
      ' giant:0 "Газовый гигант"',
      ' lane:0 "Гиперкоридор"',
      ' fallen:0 "§HУгасшая империя§!"',
      ' sentence:0 "Постройте сферу"',
      ' stale:0 "Гиперлиния"',
    ],
    "russian/random_names/names_l_russian.yml": ["l_russian:", ' name:0 "Имя"'],
  };

  const MESSAGES = {
    "a.dyson": "Delete the Dyson Sphere",
    "a.giants": { one: "{n} gas giant", other: "{n} gas giants" },
    "a.lane": "Add a hyperlane to the fallen empire’s capital",
    "a.plain": "Open the file",
  };

  it("reads the replace folder last and skips the random names", () => {
    const root = install(GAME);
    const english = join(root, "localisation", "english");
    const files = localisationFiles(english).map((f) => relative(english, f).replace(/\\/g, "/"));
    expect(files).toEqual(["terms_l_english.yml", "replace/over_l_english.yml"]);
  });

  it("pairs each term our English uses with the game's own words and the keys using it", () => {
    const root = install(GAME);
    const terms = gameTerms(
      MESSAGES,
      join(root, "localisation", "english"),
      join(root, "localisation", "russian"),
    );
    const entries = glossary(MESSAGES, terms);
    expect(entries).toEqual([
      { term: "Dyson Sphere", translations: ["Сфера Дайсона"], keys: ["a.dyson"] },
      { term: "Fallen Empire", translations: ["Угасшая империя"], keys: ["a.lane"] },
      { term: "Gas Giant", translations: ["Газовый гигант"], keys: ["a.giants"] },
      { term: "Hyperlane", translations: ["Гиперкоридор", "Гиперлиния"], keys: ["a.lane"] },
    ]);
    expect(formatGlossary(entries).split("\n")[0]).toBe("Dyson Sphere → Сфера Дайсона   [a.dyson]");
  });

  it("answers the glossary command from an install path or the environment", () => {
    const root = install(GAME);
    const localesDir = mkdtempSync(join(tmpdir(), "l10n-locales-"));
    try {
      mkdirSync(join(localesDir, "en"));
      writeFileSync(join(localesDir, "en/a.json"), JSON.stringify(MESSAGES));
      const run = (args: string[], env: Record<string, string> = {}) => {
        let out = "";
        let err = "";
        const code = main(
          args,
          localesDir,
          { write: (t: string) => (out += t) },
          { write: (t: string) => (err += t) },
          env,
        );
        return { code, out, err };
      };

      const fromPath = run(["glossary", "ru", "--json", "--install", root]);
      expect(fromPath.code).toBe(0);
      expect(Object.keys(JSON.parse(fromPath.out))).toEqual([
        "Dyson Sphere",
        "Fallen Empire",
        "Gas Giant",
        "Hyperlane",
      ]);
      expect(run(["glossary", "ru", "--all"], { SGF_STELLARIS_DIR: root }).code).toBe(0);

      const noInstall = run(["glossary", "ru"]);
      expect(noInstall.code).toBe(2);
      expect(noInstall.err).toContain("SGF_STELLARIS_DIR");
      expect(run(["glossary", "ru", "--install", join(root, "nowhere")]).code).toBe(1);
    } finally {
      rmSync(localesDir, { recursive: true, force: true });
    }
  });
});

describe("the language table", () => {
  it("names the same Stellaris folders as the app's own", () => {
    const own = Object.fromEntries(
      LANGUAGES.filter((l) => l.tag !== "en").map((l) => [l.tag, l.folder]),
    );
    expect(FOLDERS).toEqual(own);
  });
});
