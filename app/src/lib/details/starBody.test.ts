import { describe, expect, it } from "vitest";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import { planetClassView, starClassView } from "../../test/builders";
import { details, planet } from "./fixture";
import {
  eachStarKeys,
  findPlanet,
  isStar,
  isStarBody,
  joinStarNames,
  singleStarClasses,
  starCount,
  starMismatch,
  starTypeChoices,
  starTypeRows,
} from "./starBody";

const CLASSES = new Map(
  [
    starClassView("sc_g", "pc_g_star"),
    starClassView("sc_black_hole", "pc_black_hole"),
    starClassView("sc_binary_2", "pc_b_star", "pc_neutron_star"),
  ].map((c) => [c.key, c]),
);

const PLANET_CLASSES = new Map<string, PlanetClassView>(
  ["pc_g_star", "pc_b_star", "pc_neutron_star", "pc_black_hole"]
    .map((key) => planetClassView(key))
    .concat([planetClassView("pc_barren", false)])
    .map((c) => [c.key, c]),
);

describe("findPlanet", () => {
  it("finds a planet and its system in whichever system's details list it", () => {
    const read = new Map([
      [1, details({ id: 1, planets: [planet({ id: 10 })] })],
      [2, details({ id: 2, planets: [planet({ id: 20 }), planet({ id: 21, size: 8 })] })],
    ]);
    const found = findPlanet(read, 21);
    expect(found?.system).toBe(2);
    expect(found?.planet.size).toBe(8);
    expect(findPlanet(read, 99)).toBeNull();
  });
});

describe("isStarBody", () => {
  it("asks the game data, and the key alone while none is loaded", () => {
    expect(isStarBody("pc_g_star", PLANET_CLASSES, CLASSES)).toBe(true);
    expect(isStarBody("pc_barren", PLANET_CLASSES, CLASSES)).toBe(false);
    expect(isStarBody("pc_k_star", new Map(), new Map())).toBe(true);
    expect(isStarBody("pc_pulsar", new Map(), new Map())).toBe(true);
    expect(isStarBody("pc_barren", new Map(), new Map())).toBe(false);
    expect(isStarBody("star", new Map(), new Map())).toBe(true);
  });
});

describe("isStar", () => {
  it("takes a body the core gives a star class as a star, whatever its class says", () => {
    const facts = { planetClasses: PLANET_CLASSES, starClasses: CLASSES };
    expect(isStar({ class: "pc_barren", star_class: "sc_g" }, facts)).toBe(true);
    expect(isStar({ class: "pc_g_star" }, facts)).toBe(true);
    expect(isStar({ class: "pc_barren" }, facts)).toBe(false);
  });
});

describe("the star type picker", () => {
  it("offers every star planet class but the current one", () => {
    expect(starTypeChoices("pc_g_star", PLANET_CLASSES)).toEqual([
      "pc_b_star",
      "pc_neutron_star",
      "pc_black_hole",
    ]);
  });

  it("lists ordinary stars before exotic bodies, each by name", () => {
    const names = new Map([
      ["pc_b_star", "Class B Star"],
      ["pc_g_star", "Class G Star"],
      ["pc_neutron_star", "Neutron Star"],
      ["pc_black_hole", "Black Hole"],
    ]);
    const rows = starTypeRows(
      ["pc_neutron_star", "pc_g_star", "pc_black_hole", "pc_b_star"],
      (key) => names.get(key) ?? key,
    );
    expect(rows.map((r) => [r.group, r.label])).toEqual([
      ["Stars", "Class B Star"],
      ["Stars", "Class G Star"],
      ["Exotic", "Black Hole"],
      ["Exotic", "Neutron Star"],
    ]);
  });

  it("finds the single star class of a body, preferring one a new galaxy rolls", () => {
    const scripted = { ...starClassView("sc_g_scripted", "pc_g_star"), spawn_odds: 0 };
    const classes = new Map(
      [scripted, ...CLASSES.values(), starClassView("sc_g_again", "pc_g_star")].map((c) => [
        c.key,
        c,
      ]),
    );
    const singles = singleStarClasses(classes);
    expect(singles.get("pc_g_star")?.key).toBe("sc_g");
    expect(singles.get("pc_black_hole")?.key).toBe("sc_black_hole");
    expect(singles.has("pc_b_star")).toBe(false);
  });
});

describe("starMismatch", () => {
  const binary = CLASSES.get("sc_binary_2");

  it("is nothing when the bodies are the class's in any order", () => {
    expect(starMismatch(["pc_neutron_star", "pc_b_star"], binary)).toBeNull();
    expect(starMismatch(["pc_g_star"], CLASSES.get("sc_g"))).toBeNull();
  });

  it("gives the bodies' classes when they differ", () => {
    expect(starMismatch(["pc_g_star", "pc_b_star"], binary)).toEqual(["pc_g_star", "pc_b_star"]);
    expect(starMismatch(["pc_b_star", "pc_b_star"], binary)).toEqual(["pc_b_star", "pc_b_star"]);
    expect(starMismatch(["pc_b_star"], binary)).toEqual(["pc_b_star"]);
  });

  it("says nothing for an unknown class or a system with no star bodies", () => {
    expect(starMismatch(["pc_g_star"], undefined)).toBeNull();
    expect(starMismatch([], binary)).toBeNull();
  });

  it("says nothing for a class that lists no star, as a placeholder does", () => {
    const placeholder = { ...starClassView("sc_hollow"), spawn_odds: 0, placeholder: true };
    expect(starMismatch(["pc_g_star"], placeholder)).toBeNull();
    expect(starMismatch(["pc_g_star", "pc_m_star"], starClassView("sc_starless"))).toBeNull();
  });

  it("takes a class listing the stars a system may have as fitting any of them", () => {
    const shell = {
      ...starClassView("sc_shell", "pc_g_star", "pc_m_star", "pc_k_star", "pc_b_star"),
      alternatives: true,
    };
    expect(starMismatch(["pc_g_star", "pc_g_star"], shell)).toBeNull();
    expect(starMismatch(["pc_k_star"], shell)).toBeNull();
    expect(starMismatch(["pc_g_star", "pc_neutron_star"], shell)).toEqual([
      "pc_g_star",
      "pc_neutron_star",
    ]);
  });
});

describe("eachStarKeys", () => {
  it("gives a multiple star's bodies, and none for one star or a list of choices", () => {
    expect(eachStarKeys(CLASSES.get("sc_binary_2"))).toEqual(["pc_b_star", "pc_neutron_star"]);
    expect(eachStarKeys(CLASSES.get("sc_g"))).toEqual([]);
    expect(eachStarKeys(undefined)).toEqual([]);
    const shell = { ...starClassView("sc_shell", "pc_g_star", "pc_m_star"), alternatives: true };
    expect(eachStarKeys(shell)).toEqual([]);
  });
});

describe("starCount", () => {
  it("counts a multiple star's bodies, one for a list of choices, and none for no star", () => {
    expect(starCount(CLASSES.get("sc_binary_2")!)).toBe(2);
    expect(starCount(starClassView("sc_trinary_1", "pc_g_star", "pc_m_star", "pc_k_star"))).toBe(3);
    expect(starCount(CLASSES.get("sc_g")!)).toBe(1);
    const shell = { ...starClassView("sc_shell", "pc_g_star", "pc_m_star"), alternatives: true };
    expect(starCount(shell)).toBe(1);
    expect(starCount(starClassView("sc_nothing"))).toBe(0);
  });
});

describe("joinStarNames", () => {
  it("writes a run of one name once with its count, keeping the stars' order", () => {
    expect(joinStarNames(["Class F Star", "Class F Star", "Class F Star", "Class G Star"])).toBe(
      "Class F Star ×3 + Class G Star",
    );
    expect(joinStarNames(["Class G Star", "Class F Star", "Class G Star"])).toBe(
      "Class G Star + Class F Star + Class G Star",
    );
    expect(joinStarNames(["Class F Star", "Class F Star", "Class F Star"])).toBe("Class F Star ×3");
  });

  it("leaves distinct names, one name and no names as they are", () => {
    expect(joinStarNames(["B Star", "K Star"])).toBe("B Star + K Star");
    expect(joinStarNames(["B Star"])).toBe("B Star");
    expect(joinStarNames([])).toBe("");
  });
});
