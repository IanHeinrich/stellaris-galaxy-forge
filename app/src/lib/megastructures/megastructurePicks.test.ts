import { afterEach, describe, expect, it } from "vitest";
import type { MegastructureFit } from "../../generated/MegastructureFit";
import { msg, showText, t } from "../i18n";
import { ENGLISH_TAG } from "../i18n/catalogue";
import {
  GIGA,
  TYPES,
  NAMES,
  IN_SPACE,
  fitsAt,
  entries,
  planet,
  star,
  space,
  shape,
  titles,
  named,
} from "./megastructurePicks.fixture";
import {
  RING_STAGE,
  RING_WORLD_LABEL,
  RING_WORLD_SUMMARY,
  UNNAMED_TYPES,
  addLabel,
  entryHeading,
  refusalSentence,
  stageLine,
} from "./megastructureCopy";
import { megastructureEntries } from "./megastructurePicks";
import {
  defaultStage,
  entryStages,
  findStage,
  matchingEntries,
  selectedStage,
} from "./megastructureStagePick";
import { detail, inRows, megastructureFits, megastructureTypeView } from "../../test/builders";

describe("the megastructures the Add megastructure dialog lists", () => {
  it("lists every Dyson Sphere as one base game megastructure, the chains a mod builds over its site as labelled rows", () => {
    const sphere = named(entries(star), "Dyson Sphere");
    expect(shape(sphere)).toEqual({
      label: "Dyson Sphere",
      section: null,
      rows: [
        ["build", "Dyson Sphere", ["dyson_sphere_0", "dyson_sphere_5"]],
        [
          "variant",
          "A star",
          [
            "dyson_sphere_0_a_star",
            "dyson_sphere_1_a_star",
            "dyson_sphere_2_a_star",
            "dyson_sphere_5_a_star",
          ],
        ],
        ["variant", "O-Class Dyson Sphere", ["dyson_sphere_0_o_star", "dyson_sphere_5_o_star"]],
        ["ruins", "Ruined", ["dyson_sphere_ruined", "dyson_sphere_restored"]],
        [
          "ruins",
          "Ruined (A star)",
          ["dyson_sphere_ruined_a_star", "dyson_sphere_restored_a_star"],
        ],
      ],
    });
    expect(sphere?.summary).toBe("2 stages · 2 variants · ruins");
    expect(named(entries(star), "Dyson Sphere", "Zeta Structures")).toBeDefined();
  });

  it("tells stages of one name apart in brackets and shortens each to what the megastructure's name leaves", () => {
    const sphere = named(entries(star), "Dyson Sphere");
    expect(titles(sphere)).toEqual([
      ["Dyson Sphere Site | Site", "Dyson Sphere | Finished"],
      [
        "Dyson Sphere Site (A star) | Site",
        "Dyson Sphere Frame | Frame",
        "Dyson Sphere: Initial | Initial",
        "Dyson Sphere (A star) | Finished",
      ],
      ["O-Class Dyson Sphere Site | O-Class Site", "O-Class Dyson Sphere | O-Class"],
      ["Ruined Dyson Sphere | Ruined", "Dyson Sphere (Restored) | Restored"],
      ["Ruined Dyson Sphere (A star) | Ruined", "Dyson Sphere (A star, restored) | Restored"],
    ]);
    const frame = sphere!.chains[1].stages[1];
    expect([frame.index, frame.count]).toEqual([2, 4]);
  });

  it("tells a ruin apart by what its name leaves unsaid, whatever the language of the names", () => {
    const russian = new Map([
      ...NAMES,
      ["dyson_sphere_0", "Участок Сферы Дайсона"],
      ["dyson_sphere_5", "Сфера Дайсона"],
      ["dyson_sphere_ruined", "Разрушенная Сфера Дайсона"],
      ["dyson_sphere_restored", "Сфера Дайсона"],
      ["dyson_sphere_0_a_star", "Участок Сферы Дайсона"],
      ["dyson_sphere_1_a_star", "Каркас Сферы Дайсона"],
      ["dyson_sphere_2_a_star", "Сфера Дайсона: начало"],
      ["dyson_sphere_5_a_star", "Сфера Дайсона"],
      ["dyson_sphere_ruined_a_star", "Разрушенная Сфера Дайсона"],
      ["dyson_sphere_restored_a_star", "Сфера Дайсона"],
    ]);
    const sphere = named(megastructureEntries(TYPES, russian, fitsAt(star)), "Сфера Дайсона");
    expect(sphere?.chains.slice(3).map((chain) => chain.stages.map((s) => s.label))).toEqual([
      ["Разрушенная Сфера Дайсона", "Сфера Дайсона (Restored)"],
      ["Разрушенная Сфера Дайсона (A star)", "Сфера Дайсона (A star, restored)"],
    ]);
  });

  describe("in another language", () => {
    afterEach(() => showText(ENGLISH_TAG, null));

    it("words a ruin's state in the language shown", () => {
      showText(
        "de",
        new Map([
          ["megastructures.variant.ruined", "Zerstört"],
          ["megastructures.variant.restored", "Wiederhergestellt"],
          ["megastructures.variant_tagged.restored", "{tag}, wiederhergestellt"],
        ]),
      );
      const sphere = named(entries(star), "Dyson Sphere");
      expect(
        shape(sphere)
          ?.rows.slice(3)
          .map(([, label]) => label),
      ).toEqual(["Zerstört", "Zerstört (A star)"]);
      expect(titles(sphere)?.slice(3)).toEqual([
        ["Ruined Dyson Sphere | Ruined", "Dyson Sphere (Wiederhergestellt) | Wiederhergestellt"],
        [
          "Ruined Dyson Sphere (A star) | Ruined",
          "Dyson Sphere (A star, wiederhergestellt) | Wiederhergestellt",
        ],
      ]);
    });
  });

  it("names a megastructure after its main chain's finished stage, with the ruins in rows of their own and no type the game data hides", () => {
    const nexus = named(entries(planet), "Science Nexus");
    expect(shape(nexus)?.rows).toEqual([
      ["build", "Science Nexus", ["think_tank_0", "think_tank_1", "think_tank_3"]],
      ["ruins", "Ruined", ["think_tank_ruined", "think_tank_restored"]],
      ["ruins", "Permanently ruined", ["think_tank_permanently_ruined"]],
    ]);
    expect(nexus?.summary).toBe("3 stages · ruins");
    expect(matchingEntries(entries(planet), "think_tank_4")).toEqual([]);
    expect(matchingEntries(entries(star), "colossus")).toEqual([]);
    expect(titles(nexus)?.slice(1)).toEqual([
      ["Ruined Science Nexus | Ruined", "Science Nexus (Restored) | Restored"],
      ["Ruined Science Nexus (Permanently ruined) | Ruined"],
    ]);
  });

  it("lists the stage a completion swaps by star class without the swapped chain, writing the type the shell says, and not a chain a later upgrade_from names", () => {
    const listed = entries(star, { star_lifter_0: { variant: "star_lifter_0_o_star" } });
    const lifter = named(listed, "Star Lifter", GIGA);
    expect(shape(lifter)?.rows).toEqual([["build", null, ["star_lifter_0", "star_lifter_5"]]]);
    expect(lifter?.chains[0].stages.map((s) => s.variant)).toEqual([
      "star_lifter_0_o_star",
      "star_lifter_5",
    ]);
    expect(lifter?.summary).toBe("2 stages · by star class");
    expect(matchingEntries(listed, "star_lifter_5_o")).toEqual([]);
    expect(shape(named(listed, "Dyson Swarm", GIGA))?.rows).toEqual([
      ["build", null, ["dyson_swarm_1", "dyson_swarm_3"]],
    ]);
  });

  it("greys out a stage the shell refuses with its reason as a sentence, and leaves out one it does not offer", () => {
    const stage = (key: string, fits = fitsAt(star)) =>
      megastructureEntries(TYPES, NAMES, fits)
        .flatMap(entryStages)
        .find((s) => s.key === key);
    expect(stage("alderson_disk_1")?.refused).toBe(
      "Galaxy Forge can't add this yet, because building it also creates other planets or sections.",
    );
    const held = msg("errors.refusal.holds_megastructure", {
      planet: "planet 3",
      megastructure: "Gateway #1",
    });
    expect(refusalSentence(held)).toBe("Planet 3 already has Gateway #1.");
    showText("zh-Hans", new Map([["errors.megastructure.ring_world_binary", "双星系不行。"]]));
    expect(refusalSentence(msg("errors.megastructure.ring_world_binary"))).toBe("双星系不行。");
    showText(ENGLISH_TAG, null);
    expect(stage("dyson_sphere_5")?.refused).toBeNull();
    const without = new Map(fitsAt(star));
    without.delete("alderson_disk_1");
    expect(stage("alderson_disk_1", without)).toBeUndefined();
  });

  it("lists a ring world as its site and a Ring tile, opens it on the ring, and never opens the dialog on it", () => {
    const listed = entries(star);
    const ring = named(listed, t(RING_WORLD_LABEL));
    expect(shape(ring)?.rows).toEqual([
      ["ring", null, ["ring_world_1", "ring_world_2_intermediate"]],
    ]);
    expect(titles(ring)).toEqual([
      ["Ring World Site | Site", `${t(RING_WORLD_LABEL)} | ${t(RING_STAGE)}`],
    ]);
    expect(ring?.summary).toBe(t(RING_WORLD_SUMMARY));
    expect(ring?.chains[0].stages.map((s) => [s.ring === true, s.refused])).toEqual([
      [false, null],
      [true, null],
    ]);
    expect(findStage(listed, "ring_world_2_intermediate")?.stage.ring).toBe(true);
    expect(addLabel(ring!.chains[0].stages[0], ring!.chains[0])).toBe("Add Ring World Site");
    expect(addLabel(ring!.chains[0].stages[1], ring!.chains[0])).toBe("Add Ring World");
    expect(stageLine(ring!.chains[0].stages[1], ring!.chains[0])).toBeNull();
    expect(defaultStage(listed, star, null)).toBe("dyson_sphere_5");
    expect(
      defaultStage(
        listed.filter((entry) => entry === ring),
        star,
        null,
      ),
    ).toBe("ring_world_2_intermediate");
  });

  it("greys out the Ring tile with the reason the shell refuses its ring world type", () => {
    const ringTile = (over: Readonly<Record<string, Partial<MegastructureFit>>>) =>
      entries(star, over)
        .flatMap(entryStages)
        .find((s) => s.ring === true);
    expect(ringTile({})?.refused).toBeNull();
    const refusal = msg("errors.megastructure.ring_world_binary");
    expect(ringTile({ ring_world_2_intermediate: { refusal } })?.refused).toBe(
      "Can't place a ring world in a binary system.",
    );
  });

  it("shows a type no localisation names only to a filter on its key, last, under Unnamed megastructures", () => {
    const listed = entries(star);
    expect(listed.map(entryHeading).slice(-2)).toEqual(["Zeta Structures", t(UNNAMED_TYPES)]);
    const giga = listed.filter((entry) => entry.section === GIGA);
    expect(giga.map((entry) => [entry.label, entry.unnamed])).toEqual([
      ["Alderson Disk Frame", false],
      ["Dyson Swarm", false],
      ["Star Lifter", false],
      ["Uf Hyperlane A", true],
    ]);
    expect(matchingEntries(listed, "").some((entry) => entry.unnamed)).toBe(false);
    expect(matchingEntries(listed, "Hyperlane A")).toEqual([]);
    expect(matchingEntries(listed, "hyperlane").map((entry) => entry.unnamed)).toEqual([true]);
    expect(defaultStage(giga, star, null)).toBe("dyson_swarm_3");
  });

  it("keeps a base game gateway in the base game's section though a mod's file won, offers a wreck without its repair, and leaves out what the game data hides", () => {
    expect(entries(space).map(shape)).toEqual([
      { label: "Gateway", section: null, rows: [["build", null, ["gateway_0", "gateway_final"]]] },
      { label: "Hyper Relay", section: null, rows: [["build", null, ["hyper_relay"]]] },
      { label: "L-Gate", section: null, rows: [["build", null, ["lgate_base"]]] },
      {
        label: "Wrecked Battleship",
        section: GIGA,
        rows: [["build", null, ["giga_battleship_ruined"]]],
      },
    ]);
  });

  it("tells a second gateway of the same name apart by its kind, not by its first stage's state", () => {
    const outside = { place: "free", outside_gravity_well: true } as const;
    const types = [
      TYPES.get("gateway_0")!,
      TYPES.get("gateway_final")!,
      megastructureTypeView("gateway_ness_restored", {
        variant: "restored",
        upgrade_from: ["gateway_ness_ruined"],
        placement: outside,
      }),
      megastructureTypeView("gateway_ness_ruined", { variant: "ruined", placement: outside }),
    ];
    const names = new Map([
      ...NAMES,
      ["gateway_ness_restored", "Gateway"],
      ["gateway_ness_ruined", "Disabled Gateway"],
    ]);
    const listed = megastructureEntries(
      inRows(new Map(types.map((type) => [type.key, type])), [
        [["build", "gateway_0", "gateway_final"]],
        [["build", "gateway_ness_ruined", "gateway_ness_restored"]],
      ]),
      names,
      megastructureFits(types.map((type) => type.key)),
    );
    expect(listed.map(shape)).toEqual([
      {
        label: "Gateway",
        section: null,
        rows: [
          ["build", "Gateway", ["gateway_0", "gateway_final"]],
          ["variant", "Ness", ["gateway_ness_ruined", "gateway_ness_restored"]],
        ],
      },
    ]);
    expect(listed[0].chains[1].stages.map((stage) => stage.label)).toEqual([
      "Disabled Gateway",
      "Gateway (Ness)",
    ]);
  });

  it("tells the ruined gateways of a scenario apart, and pictures each ruin on a shared card by its model", () => {
    const card = "sprite:GFX_construction";
    const ruined = (key: string, over = {}) =>
      megastructureTypeView(key, { variant: "ruined", portrait: card, ...over });
    const types = [
      ruined("gateway_ness_ruined"),
      ruined("gateway_ruined", { variant_of: "gateway_0" }),
      ruined("mega_shipyard_ruined", { variant_of: "mega_shipyard_0" }),
      ruined("mod_wreck_ruined", { entity: null }),
      ruined("ehof_ruined", { portrait: "sprite:GFX_ehof" }),
      megastructureTypeView("mod_beacon", { portrait: card }),
    ];
    const listed = megastructureEntries(
      inRows(new Map(types.map((type) => [type.key, type])), [
        [["build", "gateway_ness_ruined"]],
        [["ruins", "gateway_ruined"]],
        [["ruins", "mega_shipyard_ruined"]],
      ]),
      new Map([
        ["gateway_ness_ruined", "Disabled Gateway"],
        ["gateway_ruined", "Disabled Gateway"],
        ["mega_shipyard_ruined", "Ruined Mega Shipyard"],
        ["mod_wreck_ruined", "Wreck"],
        ["ehof_ruined", "Ruined E.H.O.F."],
        ["mod_beacon", "Beacon"],
      ]),
      megastructureFits(types.map((type) => type.key)),
    );
    const gateway = named(listed, "Disabled Gateway");
    expect(shape(gateway)?.rows).toEqual([
      ["build", "Ness", ["gateway_ness_ruined"]],
      ["ruins", "Ruined", ["gateway_ruined"]],
    ]);
    expect(titles(gateway)).toEqual([
      ["Disabled Gateway (Ness) | Finished"],
      ["Disabled Gateway | Ruined"],
    ]);
    expect(gateway?.summary).toBe("1 stage · ruins");
    expect(listed.map((entry) => [entry.label, entry.portrait])).toEqual([
      ["Beacon", card],
      ["Disabled Gateway", "model:none:gateway_ness_ruined_entity:tilt40:px256"],
      ["Ruined E.H.O.F.", "sprite:GFX_ehof"],
      ["Ruined Mega Shipyard", "model:none:mega_shipyard_ruined_entity:tilt40:px256"],
      ["Wreck", card],
    ]);
  });

  it("leaves out a row of script-only types no localisation names", () => {
    expect(matchingEntries(entries(space), "blokkat_dummy").flatMap(entryStages)).toEqual([]);
  });

  it("states a stage's place in its build chain and names it on the Add button", () => {
    const listed = entries(planet);
    const at = (key: string) => {
      const found = findStage(listed, key)!;
      return [stageLine(found.stage, found.chain), addLabel(found.stage, found.chain)];
    };
    expect(named(listed, "Mega Art Installation")?.summary).toBe("4 stages");
    expect(at("mega_art_installation_2")).toEqual([
      "Stage 3 of 4: Maturity",
      "Add Maturity, stage 3 of 4",
    ]);
    expect(at("mega_art_installation_3")).toEqual([
      "Stage 4 of 4: Finished",
      "Add Mega Art Installation, stage 4 of 4",
    ]);
    expect(at("think_tank_ruined")).toEqual([null, "Add Ruined Science Nexus"]);
    const relay = findStage(entries(space), "hyper_relay")!;
    expect(stageLine(relay.stage, relay.chain)).toBeNull();
    expect(addLabel(relay.stage, relay.chain)).toBe("Add Hyper Relay");
    const finishedWord = new Map([
      ...NAMES,
      ["mega_art_installation_2", "Mega Art Installation: Finished Frame"],
    ]);
    const frame = findStage(
      megastructureEntries(TYPES, finishedWord, fitsAt(planet)),
      "mega_art_installation_2",
    )!;
    expect(addLabel(frame.stage, frame.chain)).toBe("Add Finished Frame, stage 3 of 4");
  });

  it("filters the megastructures by their own and their stages' names and keys, ignoring case", () => {
    const listed = entries(star);
    expect(matchingEntries(listed, " RUINED ").map((e) => e.label)).toEqual([
      "Dyson Sphere",
      "Science Nexus",
    ]);
    expect(matchingEntries(listed, "o_star").map((e) => e.label)).toEqual(["Dyson Sphere"]);
    expect(matchingEntries(listed, "gateway")).toEqual([]);
  });

  it("opens on the type added last where it goes, else the usual one for the spot", () => {
    expect(defaultStage(entries(star), star, "dyson_sphere_5_a_star")).toBe(
      "dyson_sphere_5_a_star",
    );
    expect(defaultStage(entries(star), star, "hyper_relay")).toBe("dyson_sphere_5");
    expect(defaultStage(entries(planet), planet, null)).toBe("think_tank_3");
    expect(defaultStage(entries(space), space, null)).toBe("hyper_relay");
    const noRelay = new Map(fitsAt(space));
    noRelay.delete("hyper_relay");
    expect(defaultStage(megastructureEntries(TYPES, NAMES, noRelay), space, null)).toBe(
      "gateway_final",
    );
    expect(defaultStage([], space, null)).toBeNull();
  });
});

describe("the stage the dialog has selected", () => {
  it("opens past a stage the save would refuse here, to the first one it takes", () => {
    const list = entries(space, {
      hyper_relay: { refusal: msg("errors.megastructure.bypass_present", { name: "Hyper Relay" }) },
    });
    expect(defaultStage(list, space, null)).toBe("gateway_final");
    expect(defaultStage(list, space, "hyper_relay")).toBe("gateway_final");
    const all = Object.fromEntries([...IN_SPACE].map((key) => [key, { refusal: detail("no") }]));
    expect(defaultStage(entries(space, all), space, null)).toBe("gateway_final");
  });

  it("selects only a stage the filter shows", () => {
    const list = entries(star);
    const visible = matchingEntries(list, "nexus");
    const found = selectedStage(list, visible, "dyson_sphere_5", star, null);
    expect(found?.stage.key).toBe("think_tank_3");
    expect(selectedStage(list, visible, null, star, null)?.stage.key).toBe("think_tank_3");
    expect(
      selectedStage(list, matchingEntries(list, "gateway"), "dyson_sphere_5", star, null),
    ).toBeNull();
    expect(selectedStage(list, list, "dyson_sphere_0", star, null)?.stage.key).toBe(
      "dyson_sphere_0",
    );
  });

  it("selects no other stage where a reload lost the one picked", () => {
    const all = entries(star);
    const left = all.filter((entry) => findStage([entry], "dyson_sphere_5") === null);
    expect(selectedStage(left, left, "dyson_sphere_5", star, "think_tank_3")).toBeNull();
    expect(selectedStage(left, left, null, star, "think_tank_3")?.stage.key).toBe("think_tank_3");
  });
});
