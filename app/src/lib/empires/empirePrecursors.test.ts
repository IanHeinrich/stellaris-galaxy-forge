import { afterEach, describe, expect, it } from "vitest";
import { showText } from "../i18n";
import { ENGLISH_TAG } from "../i18n/catalogue";
import { SYSTEMS } from "../../store/fixture";
import type { PrecursorPlaces } from "../../generated/PrecursorPlaces";
import type { PrecursorPlanetChoice } from "../../generated/PrecursorPlanetChoice";
import {
  catchUpHint,
  chosenPlanet,
  defaultPlanet,
  giveBlocked,
  giveLinks,
  heldName,
  placeHint,
  planetOptions,
  precursorOptions,
  regionNearEmpire,
  searchesPrecursors,
  searchRowName,
} from "./empirePrecursors";
import type { PrecursorChoice } from "./precursors";
import { WAITING, ready } from "../read";

const REGIONS: PrecursorChoice[] = [
  { key: "precursor_1", name: "Vultaum", index: 0 },
  { key: "precursor_5", name: "Cybrex", index: 4 },
];
const NAMES = new Map(REGIONS.map((r) => [r.key, r.name]));

/** The fixture galaxy with `key`'s flag on system `id`, owned by country 7 at system 0. */
function galaxy(id: number, key: string) {
  return new Map(
    SYSTEMS.map((s) => [
      s.id,
      {
        ...s,
        owner: s.id === 0 ? 7 : null,
        flags: s.id === id ? [{ name: key, value: { kind: "plain" as const, date: 0 } }] : [],
      },
    ]),
  );
}

describe("the legend line and the search row", () => {
  it("name the empire and every precursor it holds", () => {
    expect(heldName([], NAMES)).toBe("None");
    expect(heldName(null, NAMES)).toBe("Load game data to see it");
    const given = { kind: "given" as const, precursor: "precursor_5" };
    expect(searchRowName("United Nations of Earth", [given], NAMES)).toBe(
      "United Nations of Earth — Precursor: Cybrex",
    );
    const other = { kind: "other" as const, precursor: "precursor_1" };
    expect(searchRowName("United Nations of Earth", [other, given], NAMES)).toBe(
      "United Nations of Earth — Precursors: Vultaum, Cybrex",
    );
  });

  it("answer the word precursor or a precursor's name, not two letters", () => {
    expect(searchesPrecursors("precursor", REGIONS)).toBe(true);
    expect(searchesPrecursors("Precurs", REGIONS)).toBe(true);
    expect(searchesPrecursors("cybrex", REGIONS)).toBe(true);
    expect(searchesPrecursors("cy", REGIONS)).toBe(false);
    expect(searchesPrecursors("sol", REGIONS)).toBe(false);
  });

  describe("in another language", () => {
    afterEach(() => showText(ENGLISH_TAG, null));

    it("answer the word in the language shown, and the English one still", () => {
      showText("de", new Map([["edits.precursors.search_word", "Vorläufer"]]));
      expect(searchesPrecursors("vorläu", REGIONS)).toBe(true);
      expect(searchesPrecursors("Vorläufer Cybrex", REGIONS)).toBe(true);
      expect(searchesPrecursors("precursor", REGIONS)).toBe(true);
      expect(searchesPrecursors("vor", [])).toBe(true);
      expect(searchesPrecursors("sol", REGIONS)).toBe(false);
    });

    it("answer a word of two letters typed whole", () => {
      showText("zh-Hans", new Map([["edits.precursors.search_word", "先驱"]]));
      expect(searchesPrecursors("先驱", REGIONS)).toBe(true);
      expect(searchesPrecursors("先", REGIONS)).toBe(false);
      expect(searchesPrecursors("星海", [{ ...REGIONS[0], name: "星海" }])).toBe(true);
    });
  });
});

describe("the precursors on offer", () => {
  it("lists those with a region here, disabling the ones the install can't give", () => {
    const offers = {
      offers: [
        { key: "precursor_1", refused: "unwritable" as const },
        { key: "precursor_5" },
        { key: "precursor_zroni_1" },
      ],
      taken: [],
    };
    const options = precursorOptions(REGIONS, offers, 0, (id) => `Empire ${id}`);
    expect(options.map((o) => [o.name, o.disabledReason])).toEqual([
      ["Vultaum", "Galaxy Forge can't give this precursor yet."],
      ["Cybrex", undefined],
    ]);
    const links = giveLinks(
      ["precursor_1", "precursor_5"],
      [
        { country: 0, held: [] },
        { country: 1, held: [{ kind: "given", precursor: "precursor_5" }] },
        { country: 2, held: null },
      ],
      () => options,
      (id) => `Empire ${id}`,
    );
    expect(links).toEqual([{ country: 0, precursor: "precursor_5", text: "Give Empire 0 Cybrex" }]);
    const both = giveLinks(
      ["precursor_5"],
      [{ country: 1, held: [{ kind: "progressed", precursor: "precursor_1" }] }],
      () => options,
      (id) => `Empire ${id}`,
    );
    expect(both).toEqual([{ country: 1, precursor: "precursor_5", text: "Give Empire 1 Cybrex" }]);
  });

  it("name the precursors the game's catch-up help serves only one of", () => {
    const offers = [
      { key: "precursor_1", catch_up: true },
      { key: "precursor_5", catch_up: true },
      { key: "precursor_3", catch_up: true },
      { key: "precursor_zroni_1" },
    ];
    const names = new Map([...NAMES, ["precursor_3", "First League"]]);
    const held = (...keys: string[]) =>
      keys.map((precursor) => ({ kind: "given" as const, precursor }));
    expect(catchUpHint(held("precursor_1", "precursor_zroni_1"), offers, names)).toBeNull();
    expect(catchUpHint(null, offers, names)).toBeNull();
    expect(catchUpHint(held("precursor_1", "precursor_5"), offers, names)).toBe(
      "The game's catch-up help reaches only one of Vultaum and Cybrex, so the other can take longer to finish.",
    );
    expect(
      catchUpHint(
        held("precursor_1", "precursor_3", "precursor_5", "precursor_zroni_1"),
        offers,
        names,
      ),
    ).toBe(
      "The game's catch-up help reaches only one of Vultaum, First League and Cybrex, so the others can take longer to finish.",
    );
  });

  it("names who has a precursor only one empire can have, and keeps it for that one", () => {
    const regions = [
      { key: "precursor_zroni_1", name: "Zroni", index: 6 },
      { key: "precursor_baol_1", name: "Baol", index: 5 },
      { key: "precursor_adakkaria", name: "adAkkaria", index: 8 },
    ];
    const read = {
      offers: regions.map((r) => ({ key: r.key, places: { kind: "marks" as const } })),
      taken: [
        { key: "precursor_zroni_1", by: { kind: "given" as const, country: 1 } },
        { key: "precursor_baol_1", by: { kind: "reserved" as const, country: 2 } },
        { key: "precursor_adakkaria", by: { kind: "unknown" as const } },
      ],
    };
    const nameOf = (id: number) => ["Player", "United Nations of Earth", "Lost Makers"][id];
    const lines = (country: number) =>
      precursorOptions(regions, read, country, nameOf).map((o) => [o.label, o.disabledReason]);
    expect(lines(0)).toEqual([
      [
        "Zroni — United Nations of Earth",
        "Only one empire can have Zroni, and United Nations of Earth has it.",
      ],
      [
        "Baol — reserved by Lost Makers",
        "Only one empire can have Baol, and Lost Makers has reserved it.",
      ],
      [
        "adAkkaria — another empire",
        "Only one empire can have adAkkaria, and another empire has it.",
      ],
    ]);
    expect(lines(2).slice(0, 2)).toEqual([
      ["Zroni — United Nations of Earth", expect.any(String)],
      ["Baol — reserved by Lost Makers", undefined],
    ]);
    expect(lines(1)[0]).toEqual(["Zroni", undefined]);
    expect(precursorOptions(regions, read, 0, nameOf)[0].places).toEqual({ kind: "marks" });
  });

  it.each([
    [{ kind: "dig_site", site_type: "s" }, "starts at a dig site. Choose the planet it's on"],
    [{ kind: "anomaly", category: "a" }, "starts with an anomaly. Choose the planet it's on"],
    [{ kind: "marks" }, "starts on a planet. Choose the planet"],
  ] as [PrecursorPlaces, string][])(
    "words where a story starts for any name, for %j",
    (at, says) => {
      expect(placeHint("Inetian Traders", at)).toBe(
        `The story of Inetian Traders ${says}, with the nearest to your capital first.`,
      );
    },
  );

  it("counts a region as near within five jumps of the empire's systems", () => {
    expect(regionNearEmpire(galaxy(3, "precursor_5"), 7, 0, "precursor_5")).toBe(true);
    expect(regionNearEmpire(galaxy(5, "precursor_5"), 7, 0, "precursor_5")).toBe(false);
    expect(regionNearEmpire(galaxy(3, "precursor_5"), 9, 5, "precursor_5")).toBe(false);
  });
});

describe("the Planet row", () => {
  const planet = (body: number, system: number, more: Partial<PrecursorPlanetChoice> = {}) => ({
    body,
    system,
    name: `Planet ${body}`,
    class: "pc_barren",
    class_name: "Barren World",
    ...more,
  });
  const PLANETS: PrecursorPlanetChoice[] = [
    planet(10, 1, { jumps: 1, refused: { kind: "dig_site", site_type: "site_zroni_1" } }),
    planet(11, 1, { jumps: 1 }),
    planet(12, 2, { jumps: 3, refused: { kind: "anomaly", category: "ZRONI_CAT" } }),
    planet(13, 2, { jumps: 3 }),
  ];

  it("names each planet, its class and how far it is, and says why one can't take it", () => {
    expect(planetOptions(PLANETS).map((o) => [o.body, o.label, o.disabledReason])).toEqual([
      [10, "Planet 10 — Barren World, 1 jump", "Has a dig site already"],
      [11, "Planet 11 — Barren World, 1 jump", undefined],
      [12, "Planet 12 — Barren World, 3 jumps", "Has an anomaly already"],
      [13, "Planet 13 — Barren World, 3 jumps", undefined],
    ]);
  });

  it("starts on the first planet that can take it, in the link's system where it has one", () => {
    expect(defaultPlanet(PLANETS, null)).toBe(11);
    expect(defaultPlanet(PLANETS, 2)).toBe(13);
    expect(defaultPlanet(PLANETS, 5)).toBe(11);
    expect(defaultPlanet([PLANETS[0]], null)).toBeNull();
  });

  it("keeps the planet picked only while it is listed and free", () => {
    const read = ready(PLANETS);
    expect(chosenPlanet(read, 13, null)).toBe(13);
    expect(chosenPlanet(read, 12, null)).toBe(11);
    expect(chosenPlanet(read, 99, 2)).toBe(13);
    expect(chosenPlanet(WAITING, 13, null)).toBeNull();
    expect(chosenPlanet({ kind: "failed", message: "x" }, 13, null)).toBeNull();
  });

  it("says why Give waits", () => {
    const site = { kind: "dig_site" as const, site_type: "s" };
    const anomaly = { kind: "anomaly" as const, category: "c" };
    const read = (planets: PrecursorPlanetChoice[]) => ready(planets);
    expect(giveBlocked(WAITING, null, "Zroni", site)).toBe("Reading the planets");
    expect(giveBlocked({ kind: "failed", message: "x" }, null, "Zroni", site)).toBe(
      "Couldn't read the planets",
    );
    expect(giveBlocked(read([]), null, "Zroni", site)).toBe(
      "No planet in the systems of Zroni can take it",
    );
    expect(giveBlocked(read([PLANETS[2]]), null, "Jinxon", anomaly)).toBe(
      "Every planet in the systems of Jinxon has an anomaly already",
    );
    expect(giveBlocked(read(PLANETS), null, "Zroni", site)).toBe("Choose a planet first");
    expect(giveBlocked(read(PLANETS), 11, "Zroni", site)).toBeNull();
  });
});
