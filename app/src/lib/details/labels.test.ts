import { afterEach, describe, expect, it } from "vitest";
import { showText } from "../i18n";
import { ENGLISH_TAG } from "../i18n/catalogue";
import type { BypassLink } from "../../generated/BypassLink";
import type { MegastructureView } from "../../generated/MegastructureView";
import type { StarbaseLevelView } from "../../generated/StarbaseLevelView";
import type { WormholeSummary } from "../../generated/WormholeSummary";
import { megastructureTypeView, starbaseLevelView, starbaseSummary } from "../../test/builders";
import { COUNTRY, details, fleet, planet } from "./fixture";
import { type BypassKinds, bypassIconKey } from "./icons";
import {
  bypassIcons,
  bypassPageTitle,
  detailNameKeys,
  megastructureIcon,
  planetClassLabel,
  planetLine,
  siteIcon,
} from "./labels";
import {
  isBypassMegastructure,
  isGatewayMegastructure,
  megastructureLabel,
  megastructureName,
  megastructureParts,
  shownMegastructures,
} from "../megastructures/megastructureLabels";
import {
  isWaystationLevel,
  starbaseFrame,
  starbaseKeys,
  starbaseLabel,
  starbaseName,
  starbaseShown,
  waystationType,
} from "./starbaseLabels";

const NO_LEVELS = new Map<string, StarbaseLevelView>();
const NO_TYPES = new Map<string, MegastructureView>();

describe("starbaseKeys / starbaseLabel", () => {
  const levels = new Map<string, StarbaseLevelView>(
    [
      starbaseLevelView("starbase_level_citadel", { icon_frame: 5, owner_built: true }),
      starbaseLevelView("starbase_level_outpost", { map_icon: false, owner_built: true }),
      starbaseLevelView("starbase_level_hut", { empire_shield: true }),
    ].map((level) => [level.key, level]),
  );

  it("names the level glyph", () => {
    expect(starbaseKeys("starbase_level_citadel", levels)).toEqual([
      "sprite:GFX_starbase_ship_size_small#5",
      "sprite:GFX_starbase_outliner#5",
    ]);
  });

  it("shows the owner's flag symbol for a level that displays the empire shield", () => {
    const clan = { ...COUNTRY, flag_icon: { category: "pirate", file: "flag_pirate_5.dds" } };
    expect(starbaseKeys("starbase_level_hut", levels, clan)).toEqual([
      "symbol:pirate/flag_pirate_5.dds",
    ]);
    expect(starbaseKeys("starbase_level_marauder", levels, clan)).toEqual([
      "symbol:pirate/flag_pirate_5.dds",
    ]);
    expect(starbaseKeys("starbase_level_hut", levels)).toEqual([
      "sprite:GFX_starbase_ship_size_small#1",
      "sprite:GFX_starbase_outliner#1",
    ]);
  });

  it("falls back to the outpost glyph for an unknown level or one without a frame", () => {
    expect(starbaseKeys("starbase_level_marauder", levels)).toEqual([
      "sprite:GFX_starbase_ship_size_small#1",
      "sprite:GFX_starbase_outliner#1",
    ]);
    expect(starbaseKeys("starbase_level_outpost", levels)).toEqual([
      "sprite:GFX_starbase_ship_size_small#1",
      "sprite:GFX_starbase_outliner#1",
    ]);
  });

  it("shows and frames a level as the game data says, whatever its key", () => {
    const fallen = new Map(
      [
        starbaseLevelView("starbase_level_fe_outpost", { map_icon: false }),
        starbaseLevelView("starbase_level_bastion", { owner_built: true, waystation: true }),
      ].map((level) => [level.key, level]),
    );
    expect(starbaseShown("starbase_level_fe_outpost", fallen)).toBe(false);
    expect(starbaseFrame("starbase_level_fe_outpost", fallen)).toBe("poi");
    expect(starbaseShown("starbase_level_bastion", fallen)).toBe(true);
    expect(starbaseFrame("starbase_level_bastion", fallen)).toBe("station");
    expect(isWaystationLevel("starbase_level_bastion", fallen)).toBe(true);
    expect(isWaystationLevel("starbase_level_fe_outpost", fallen)).toBe(false);
  });

  it("hides a plain outpost and shows every other level without game data", () => {
    expect(starbaseShown("starbase_level_outpost", NO_LEVELS)).toBe(false);
    expect(starbaseShown("starbase_level_starport", NO_LEVELS)).toBe(true);
    expect(starbaseShown("starbase_level_marauder", NO_LEVELS)).toBe(true);
  });

  it("frames owner-built levels as stations and everything else as a point of interest without game data", () => {
    expect(starbaseFrame("starbase_level_citadel", NO_LEVELS)).toBe("station");
    expect(starbaseFrame("starbase_level_outpost", NO_LEVELS)).toBe("station");
    expect(starbaseFrame("starbase_level_marauder", NO_LEVELS)).toBe("poi");
    expect(starbaseFrame("starbase_level_caravaneer", NO_LEVELS)).toBe("poi");
  });

  it.each([
    ["starbase_level_starport", "Starport"],
    ["starbase_level_marauder", "Marauder"],
  ])("labels a level from its key: %s", (level, label) => {
    expect(starbaseLabel(level)).toBe(label);
  });
});

describe("starbaseName", () => {
  const levels = new Map(
    [
      starbaseLevelView("starbase_level_starport", { ship_size: "starbase_starport" }),
      starbaseLevelView("starbase_level_orbital_ring_tier_1", { ship_size: "orbital_ring_tier_1" }),
      starbaseLevelView("starbase_level_synth_queen_big", {
        ship_size: "big_starbase_synth_queen",
      }),
      starbaseLevelView("starbase_level_hatchery", { ship_size: "starbase_hatchery" }),
    ].map((level) => [level.key, level]),
  );
  const names = new Map([
    ["starbase_starport", "星港"],
    ["orbital_ring_tier_1", "星环基地"],
    ["big_starbase_synth_queen", "合成女王"],
    ["starbase_hatchery", ""],
  ]);

  it.each([
    ["starbase_level_starport", "星港"],
    ["starbase_level_orbital_ring_tier_1", "星环基地"],
    ["starbase_level_synth_queen_big", "合成女王"],
  ])("names a level as the game names its ship size: %s", (level, label) => {
    expect(starbaseName(level, levels, names)).toBe(label);
  });

  it("makes the key readable where the game has no text for it, or no game data is loaded", () => {
    expect(starbaseName("starbase_level_hatchery", levels, names)).toBe("Hatchery");
    expect(starbaseName("starbase_level_waystation_2", new Map(), new Map())).toBe("Wayport");
  });
});

describe("waystations", () => {
  it.each([
    ["starbase_level_waystation_1", "Waystation"],
    ["starbase_level_waystation_2", "Wayport"],
    ["starbase_level_waystation_3", "Wayhold"],
    ["starbase_level_waystation", "Waystation"],
    ["starbase_level_waystation_9", "Waystation"],
  ])("names the three levels the game gives a network's stations: %s", (level, label) => {
    expect(isWaystationLevel(level, NO_LEVELS)).toBe(true);
    expect(starbaseLabel(level)).toBe(label);
  });

  it("keeps a waystation shown, framed as a point of interest", () => {
    expect(starbaseShown("starbase_level_waystation_1", NO_LEVELS)).toBe(true);
    expect(starbaseFrame("starbase_level_waystation_1", NO_LEVELS)).toBe("poi");
    expect(isWaystationLevel("starbase_level_starport", NO_LEVELS)).toBe(false);
  });

  it.each([
    ["swaystation_research", "research"],
    ["swaystation_energy", "energy"],
    ["swaystation_mining", "mining"],
    ["swaystation_trade", "trade"],
    ["swaystation_piracy", "piracy"],
    ["swaystation", null],
    ["swaystation_wizardry", null],
    ["starbase_starport", null],
  ])("reads the type the entry's kind names: %s", (kind, type) => {
    expect(waystationType(kind)).toBe(type);
  });
});

describe("planetClassLabel", () => {
  it.each([
    ["pc_tropical", "Tropical World"],
    ["pc_gas_giant", "Gas Giant"],
    ["pc_habitat", "Habitat"],
    ["pc_ringworld_habitable", "Ringworld"],
  ])("humanises a class key, naming habitable ones as worlds: %s", (planetClass, label) => {
    expect(planetClassLabel(planetClass)).toBe(label);
  });
});

describe("megastructureParts / megastructureLabel / megastructureIcon", () => {
  const NAMES = new Map<string, string>();

  it.each([
    ["ring_world_ruined", { name: "Ring World", state: "ruined", warn: true }],
    ["dyson_sphere_2", { name: "Dyson Sphere", state: "stage 2", warn: false }],
    ["dyson_gun_0_restored", { name: "Dyson Gun", state: "restored", warn: false }],
    ["think_tank_0", { name: "Think Tank", state: "under construction", warn: false }],
    ["gateway_final", { name: "Gateway", state: "complete", warn: false }],
    ["lgate_base", { name: "L-Gate", state: "complete", warn: false }],
  ])("reads the name and the state the type name encodes: %s", (kind, parts) => {
    expect(megastructureParts(kind, NO_TYPES)).toEqual(parts);
  });

  it("says the state the game data gives a type, whatever its key", () => {
    const types = new Map(
      [
        megastructureTypeView("dyson_sphere_5"),
        megastructureTypeView("dyson_sphere_0", { progress: { progress: "site" } }),
        megastructureTypeView("dyson_swarm_1", { progress: { progress: "stage", stage: 1 } }),
        megastructureTypeView("gateway_derelict", { variant: "derelict" }),
      ].map((type) => [type.key, type]),
    );
    const parts = (kind: string) => megastructureParts(kind, types);
    expect(parts("dyson_sphere_5")).toEqual({
      name: "Dyson Sphere",
      state: "complete",
      warn: false,
    });
    expect(parts("dyson_sphere_0").state).toBe("under construction");
    expect(parts("dyson_swarm_1").state).toBe("stage 1");
    expect(parts("gateway_derelict")).toMatchObject({ state: "derelict", warn: true });
  });

  it("names a kind as the game localises it, else from its key", () => {
    const names = new Map([
      ["dyson_sphere", "Dyson Sphere"],
      ["think_tank", "\u200b"],
    ]);
    expect(megastructureName("dyson_sphere", names)).toBe("Dyson Sphere");
    expect(megastructureName("think_tank", names)).toBe("Think Tank");
    expect(megastructureName("ring_world_ruined", names)).toBe("Ring World (ruined)");
  });

  it.each([
    ["ring_world_ruined", "Ring World (ruined)"],
    ["dyson_sphere_3", "Dyson Sphere (stage 3)"],
    ["dyson_gun_0_restored", "Dyson Gun (restored)"],
    ["gateway_0", "Gateway"],
    ["gateway_final", "Gateway"],
    ["lgate_base", "L-Gate"],
    ["hyper_relay", "Hyper Relay"],
  ])("humanises the kind with its state or stage in brackets: %s", (kind, label) => {
    expect(megastructureLabel(kind)).toBe(label);
  });

  it("collapses every megastructure into one generic icon, titled by the one or the count", () => {
    const one = megastructureIcon(
      [{ id: 1, kind: "ring_world_ruined", owner: null, planet: null, at: null, culture: null }],
      NAMES,
    );
    expect(one).toEqual({
      keys: ["sprite:GFX_ship_class_small#22"],
      glyph: "◈",
      label: "Ring World (ruined)",
      frame: "poi",
    });
    const two = megastructureIcon(
      [
        { id: 1, kind: "ring_world_ruined", owner: null, planet: null, at: null, culture: null },
        { id: 2, kind: "dyson_sphere_3", owner: 4, planet: null, at: null, culture: null },
      ],
      NAMES,
    );
    expect(two?.label).toBe("2 megastructures");
    expect(megastructureIcon([], NAMES)).toBeNull();
  });

  it("leaves gateways, L-Gates and hyper relays to the bypass icon", () => {
    const lgate = { id: 1, kind: "lgate_base", owner: null, planet: null, at: null, culture: null };
    const gateway = {
      id: 2,
      kind: "gateway_final",
      owner: 3,
      planet: null,
      at: null,
      culture: null,
    };
    const relay = { id: 3, kind: "hyper_relay", owner: 3, planet: null, at: null, culture: null };
    const ring = {
      id: 4,
      kind: "ring_world_ruined",
      owner: null,
      planet: null,
      at: null,
      culture: null,
    };
    expect(shownMegastructures([lgate, gateway, relay, ring], NO_TYPES)).toEqual([ring]);
    expect(megastructureIcon([], NAMES)).toBeNull();
    expect(megastructureIcon([ring], NAMES)?.label).toBe("Ring World (ruined)");
    expect(
      ["lgate_base", "gateway_final", "hyper_relay", "ring_world_ruined"].map((kind) =>
        isBypassMegastructure(kind, NO_TYPES),
      ),
    ).toEqual([true, true, true, false]);
    expect(
      ["gateway_final", "lgate_base"].map((kind) => isGatewayMegastructure(kind, NO_TYPES)),
    ).toEqual([true, false]);
  });

  it("goes by the type's bypass where the game data has the type", () => {
    const types = new Map(
      [
        megastructureTypeView("gateway_0"),
        megastructureTypeView("mod_gate", { bypass_type: "gateway" }),
        megastructureTypeView("quantum_catapult_3", { bypass_type: "quantum_catapult" }),
      ].map((type) => [type.key, type]),
    );
    const kinds = [...types.keys()];
    expect(kinds.map((kind) => isBypassMegastructure(kind, types))).toEqual([false, true, true]);
    expect(kinds.map((kind) => isGatewayMegastructure(kind, types))).toEqual([false, true, false]);
  });
});

describe("siteIcon", () => {
  it("collapses the sites the same way", () => {
    expect(siteIcon(["site_tiyanki_graveyard"], new Map())?.label).toBe("Tiyanki Graveyard");
    expect(siteIcon(["site_a", "site_b"], new Map())?.label).toBe("2 archaeological sites");
    expect(siteIcon([], new Map())).toBeNull();
  });

  it("names one site as the game does", () => {
    const names = new Map([["site_tiyanki_graveyard", "Tiyanki Grave Mound"]]);
    expect(siteIcon(["site_tiyanki_graveyard"], names)?.label).toBe("Tiyanki Grave Mound");
  });
});

describe("planetLine", () => {
  const owner = (id: number) => `Country ${id}`;

  it("lists class, size and the colony tags", () => {
    const p = planet({ size: 16, colonised: true, capital: true, owner: 3 });
    expect(planetLine(p, "Earth", "Continental World", owner)).toEqual({
      label: "Earth",
      value: "Continental World · size 16 · capital · colonised by Country 3",
      stacked: true,
    });
  });

  it("shows the game's size glyph inline when its texture is available", () => {
    const p = planet({ size: 25 });
    expect(planetLine(p, "Cytonox", "Tropical World", owner, true).value).toEqual([
      "Tropical World",
      " ",
      { icon: "sprite:GFX_text_planetsize" },
      " 25",
    ]);
    expect(
      planetLine(p, "Cytonox", "Tropical World", owner, true, "sprite:GFX_planet_type_tropical")
        .label,
    ).toEqual([{ icon: "sprite:GFX_planet_type_tropical" }, " Cytonox"]);
  });

  it("omits an unknown size and tags pre-FTL worlds without an owner", () => {
    const p = planet({ pre_ftl: true, colonised: true, owner: 9 });
    expect(planetLine(p, "Vega II", "Arid World", owner).value).toBe("Arid World · pre-FTL");
  });
});

describe("detailNameKeys", () => {
  const nested = (key: string, variable: string, value: string) => ({
    key,
    literal: false,
    variables: [{ name: variable, value: { key: value, literal: false, variables: [] } }],
  });

  it("collects planet, fleet and station template keys, megastructure types, anomaly categories and canonical resource ids", () => {
    const d = details({
      planets: [
        planet({
          name: nested("PLANET_NAME_FORMAT", "NAME", "NAME_Alpha"),
          anomaly: "AIANOM_RESEARCHDEPO_CAT",
        }),
      ],
      fleets_present: [fleet({ military_power: 1 })],
      starbase: {
        level: "starbase_level_outpost",
        kind: "starbase_outpost",
        name: nested("STARBASE_NAME_FORMAT", "PLANET", "NAME_Rijjin"),
        name_key: "STARBASE_NAME_FORMAT",
        owner: null,
        modules: [],
        buildings: [],
        id: 0,
        hull: 0,
        max_hull: 0,
        at: null,
        planet: null,
        culture: null,
        shipyard: false,
      },
      megastructures: [
        { id: 3, kind: "think_tank_3", owner: null, planet: null, at: null, culture: null },
      ],
      resources: [
        { resource: "engineering", amount: 5 },
        { resource: "energy", amount: 1 },
      ],
    });
    expect(detailNameKeys(d)).toEqual([
      "PLANET_NAME_FORMAT",
      "NAME",
      "NAME_Alpha",
      "pc_continental",
      "AIANOM_RESEARCHDEPO_CAT",
      "NAME_Fleet",
      "STARBASE_NAME_FORMAT",
      "PLANET",
      "NAME_Rijjin",
      "think_tank_3",
      "engineering_research",
      "energy",
    ]);
  });
});

describe("detailNameKeys for what the labels look up", () => {
  it("asks for classes, waystation types, ship sizes and dig sites", () => {
    const keys = detailNameKeys(
      details({
        planets: [planet({ class: "pc_arid" }), planet({ class: "" })],
        fleets_present: [fleet({ ship_sizes: [{ key: "science", count: 1 }] })],
        starbase: starbaseSummary({
          level: "starbase_level_waystation_1",
          kind: "swaystation_research",
        }),
        sites: [{ id: 1, kind: "site_tiyanki_graveyard", planet: 0 }],
      }),
    );
    expect(keys).toEqual(
      expect.arrayContaining([
        "pc_arid",
        "science",
        "swaystation_research",
        "site_tiyanki_graveyard",
      ]),
    );
    expect(keys).not.toContain("");
  });
});

describe("bypassIcons", () => {
  const bypasses: BypassLink[] = [
    { type: "wormhole", a: 1, b: 2 },
    { type: "gateway", system: 2, active: false },
    { type: "gateway", system: 3, active: true },
    { type: "l_gate", system: 2 },
    { type: "other", system: 2, kind: "relay_bypass" },
  ];

  it("lists the bypasses touching a system with the game's ship-class frames", () => {
    const icons = bypassIcons(bypasses, 2);
    expect(icons.map((i) => i.label)).toEqual([
      "Natural wormhole",
      "Gateway (inactive)",
      "L-Gate",
      "Relay Bypass",
    ]);
    expect(icons.map((i) => i.keys[0])).toEqual([
      "sprite:GFX_ship_class_small#12",
      "sprite:GFX_ship_class_small#25",
      "sprite:GFX_ship_class_small#30",
      "sprite:GFX_ship_class_small#30",
    ]);
    expect(bypassIcons(bypasses, 3).map((i) => i.label)).toEqual(["Gateway"]);
    expect(bypassIcons(bypasses, 4)).toEqual([]);
  });

  it("takes the frame from the game's own bypass definitions when they are loaded", () => {
    const kinds: BypassKinds = new Map([
      [
        "gateway",
        { key: "gateway", icon_frame: 7, always_active: false, scripted_connection: false },
      ],
      [
        "relay_bypass",
        { key: "relay_bypass", icon_frame: null, always_active: false, scripted_connection: false },
      ],
    ]);
    expect(bypassIconKey("gateway", kinds)).toBe("sprite:GFX_ship_class_small#7");
    expect(bypassIconKey("modded_rift", kinds)).toBe("sprite:GFX_ship_class_small#25");
    expect(bypassIcons(bypasses, 2, kinds).map((i) => i.keys[0])).toEqual([
      "sprite:GFX_ship_class_small#12",
      "sprite:GFX_ship_class_small#7",
      "sprite:GFX_ship_class_small#30",
      undefined,
    ]);
  });

  it("gives a kind the game defines with no icon none, rather than the vanilla frame", () => {
    const kinds: BypassKinds = new Map([
      [
        "relay_bypass",
        { key: "relay_bypass", icon_frame: null, always_active: false, scripted_connection: false },
      ],
    ]);
    expect(bypassIconKey("relay_bypass", kinds)).toBeNull();
    const icons = bypassIcons(bypasses, 2, kinds);
    expect(icons[icons.length - 1].keys).toEqual([]);
  });

  it("leaves out the bypasses the system's own wormholes already list", () => {
    const hole = (kind: string): WormholeSummary => ({
      id: 0,
      bypass: 0,
      kind,
      partner: null,
      x: 0,
      y: 0,
    });
    const links: BypassLink[] = [
      { type: "wormhole", a: 1, b: 2 },
      { type: "other", system: 2, kind: "shroud_tunnel" },
      { type: "other", system: 2, kind: "relay_bypass" },
    ];
    const labels = bypassIcons(links, 2, undefined, [hole("wormhole"), hole("shroud_tunnel")]).map(
      (i) => i.label,
    );
    expect(labels).toEqual(["Relay Bypass"]);
  });
});

describe("the title of the link to a bypass's page", () => {
  afterEach(() => showText(ENGLISH_TAG, null));

  it("is one message per kind the app names, so a translation keeps its own case", () => {
    expect(bypassPageTitle("gateway")).toBe("Open the gateway's page");
    expect(bypassPageTitle("lgate")).toBe("Open the L-Gate's page");
    expect(bypassPageTitle("mod_bypass")).toBe("Open the mod bypass's page");
    showText("de", new Map([["details.bypass.page_gateway", "Die Seite des Gateways öffnen"]]));
    expect(bypassPageTitle("gateway")).toBe("Die Seite des Gateways öffnen");
  });
});
