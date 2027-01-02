import { describe, expect, it } from "vitest";
import {
  clusterPick,
  detail,
  initializerView,
  initPlanetView,
  pickSummary,
} from "../../test/builders";
import type { DepositView } from "../../generated/DepositView";
import type { InitializerView } from "../../generated/InitializerView";
import { notedRecent, pinToggle } from "../browsePicks";
import type { SpecialEntry } from "../specialPicks";
import {
  browserEntries,
  browserGroups,
  browserKey,
  initializerTotals,
  type BrowserGroup,
} from "./initializerBrowser";

const INSTALL = "C:/Stellaris";
const VANILLA = `${INSTALL}/common/solar_system_initializers`;
const MOD_A = "C:/Users/someone/Documents/Paradox Interactive/Stellaris/mod/more_stars";

const entry = (
  name: string,
  source: string,
  rest: Partial<InitializerView> = {},
): InitializerView => initializerView({ name, source, ...rest });

const SOL = entry("sol_system", `${VANILLA}/sol_initializers.txt`, {
  usage: "misc_system_init",
  planet_count: 3,
  planets: [
    initPlanetView({ class: "star", deposits: ["d_energy_3"] }),
    initPlanetView({
      class: "pc_continental",
      deposits: ["d_minerals_5", "d_energy_3"],
      moons: [
        initPlanetView({ class: "pc_barren", deposits: ["d_society_2", "d_nowhere", "d_odd"] }),
      ],
    }),
  ],
});

const LIST: InitializerView[] = [
  SOL,
  entry("empire_init_01", `${VANILLA}/empire_initializers.txt`, {
    usage: "empire_init",
    empire_spawn: true,
  }),
  entry("lost_colony", `${VANILLA}/federations_initializers.txt`, { usage: "origin" }),
  entry("misc_init_03", `${VANILLA}/misc_system_initializers.txt`, { usage: "misc_system_init" }),
  entry("hostile_init_01", `${VANILLA}/hostile_system_initializers.txt`),
  entry("prethoryn_init", `${VANILLA}/crisis_initializers.txt`),
  entry("dragon_init", `${VANILLA}/leviathans_system_initializers.txt`),
  entry("marauder_init_01", `${VANILLA}/marauder_initializers.txt`, { usage: "nomad_init" }),
  entry("dyson_sphere_init_01", `${VANILLA}/misc_system_initializers.txt`),
  entry("more_stars_init", `${MOD_A}/common/solar_system_initializers/stars.txt`, {
    mod_name: "More Stars",
  }),
  entry("more_empire", `${MOD_A}/common/solar_system_initializers/stars.txt`, {
    mod_name: "More Stars",
    empire_spawn: true,
  }),
  entry("other_mod_init", "D:/other/common/solar_system_initializers/a.txt", {
    mod_name: "Another Mod",
  }),
];

/** The special systems the document offers: a unique one, one a mod adds and a cluster. */
const layout = (key: string, unique: boolean, group: string | null): SpecialEntry => ({
  kind: "layout",
  pick: {
    layout: {
      key,
      label: detail(key),
      unique,
      capped: false,
      in_galaxy: 0,
      dlc: null,
      group,
    },
    summary: pickSummary(),
    varies: false,
  },
});
const SPECIAL: SpecialEntry[] = [
  { kind: "cluster", pick: clusterPick({ key: "ratlings", label: detail("Ratlings") }) },
  layout("dyson_sphere_init_01", true, null),
  layout("other_mod_init", false, "Another Mod"),
];

const names = (group: BrowserGroup | undefined) => group?.entries.map(browserKey) ?? [];
const groupsOf = (
  special: SpecialEntry[] = SPECIAL,
  clusters = true,
  pinned: string[] = [],
  recent: string[] = [],
) => browserGroups(browserEntries(LIST, special, clusters), pinned, recent, new Map());
/** Each group's name, a part's set in, and the rows it holds. */
const tree = (groups: BrowserGroup[]) =>
  groups.map((g) => [`${g.apart ? "| " : g.part ? "  " : ""}${g.label}`, ...names(g)]);

const OWN = [
  ["| Empire starts", "empire_init_01", "more_empire"],
  ["Origins", "lost_colony"],
  ["Marauders", "marauder_init_01"],
  ["Guardians and crises", "dragon_init", "hostile_init_01", "prethoryn_init"],
];
const MODS = [
  ["| From mods", "more_empire", "more_stars_init", "other_mod_init"],
  ["  Another Mod", "other_mod_init"],
  ["  More Stars", "more_empire", "more_stars_init"],
];

describe("browserGroups", () => {
  it("lists the kinds, the special systems, each mod's, then the game's other files", () => {
    expect(tree(groupsOf())).toEqual([
      ...OWN,
      ["| Special systems", "dyson_sphere_init_01", "other_mod_init", "cluster:ratlings"],
      ["  Unique", "dyson_sphere_init_01"],
      ["  Clusters", "cluster:ratlings"],
      ["  From mods", "other_mod_init"],
      ...MODS,
      ["| Other systems", "misc_init_03", "sol_system"],
      ["  Ordinary systems", "misc_init_03"],
      ["  Sol", "sol_system"],
    ]);
  });

  it("offers no cluster to a system that stands, and holds every row without special systems", () => {
    expect(names(groupsOf(SPECIAL, false).find((g) => g.id === "special"))).toEqual([
      "dyson_sphere_init_01",
      "other_mod_init",
    ]);
    expect(tree(groupsOf([]))).toEqual([
      ...OWN,
      ...MODS,
      ["| Other systems", "dyson_sphere_init_01", "misc_init_03", "sol_system"],
      ["  Ordinary systems", "dyson_sphere_init_01", "misc_init_03"],
      ["  Sol", "sol_system"],
    ]);
  });

  it("says in plain words what a file of the game's holds, and names any other after it", () => {
    const files = [
      "megacorp_intializers",
      "pre_ftl_initializers",
      "prescripted_species_systems",
      "empire_initializers",
      "ancient_relics_initializers",
      "infernals_system_initializers",
    ];
    const list = files.map((file, i) => entry(`init_${i}`, `${VANILLA}/${file}.txt`));
    const groups = browserGroups(browserEntries(list, [], true), [], [], new Map());
    expect(tree(groups)).toEqual([
      ["| Other systems", "init_0", "init_1", "init_2", "init_3", "init_4", "init_5"],
      ["  Ancient relics", "init_4"],
      ["  Infernals", "init_5"],
      ["  Megacorp", "init_0"],
      ["  Near empire starts", "init_3"],
      ["  Near premade empires", "init_2"],
      ["  Pre-FTL systems", "init_1"],
    ]);
  });

  it("puts the pinned and recent rows first, in the order given, less those it hasn't got", () => {
    const groups = groupsOf(
      SPECIAL,
      true,
      ["sol_system", "long_gone_init", "cluster:ratlings"],
      ["more_stars_init", "also_gone"],
    );
    expect(tree(groups).slice(0, 3)).toEqual([
      ["Pinned", "sol_system", "cluster:ratlings"],
      ["Recent", "more_stars_init"],
      OWN[0],
    ]);
  });
});

describe("browserEntries", () => {
  it("go by the name a player reads, not by the key", () => {
    const list = [
      entry("a_init", `${VANILLA}/a.txt`, { label: detail("Zanaam") }),
      entry("z_init", `${VANILLA}/a.txt`, { label: detail("Arcadia") }),
    ];
    expect(browserEntries(list, [], true).map(browserKey)).toEqual(["z_init", "a_init"]);
  });
});

function deposit(key: string, produces: Array<[string, number]>): [string, DepositView] {
  return [
    key,
    { key, icon: null, category: null, produces, is_for_colonizable: true, station: null },
  ];
}

const DEPOSITS = new Map<string, DepositView>([
  deposit("d_minerals_5", [["minerals", 5]]),
  deposit("d_energy_3", [["energy", 3]]),
  deposit("d_society_2", [["society_research", 2]]),
  deposit("d_odd", [["sr_unheard_of", 1]]),
]);

describe("initializerTotals", () => {
  it("sums every body and moon in the game's display order", () => {
    expect(initializerTotals(SOL, DEPOSITS)).toEqual([
      ["energy", 6],
      ["minerals", 5],
      ["society_research", 2],
      ["sr_unheard_of", 1],
    ]);
  });

  it("is empty when nothing the initializer spawns produces anything", () => {
    expect(initializerTotals(LIST[1], DEPOSITS)).toEqual([]);
    expect(
      initializerTotals(
        entry("bare", `${VANILLA}/a.txt`, { planets: [initPlanetView({ class: "pc_barren" })] }),
        DEPOSITS,
      ),
    ).toEqual([]);
  });
});

describe("pinToggle", () => {
  it("pins an initializer last and unpins one that is already there", () => {
    expect(pinToggle([], "a")).toEqual(["a"]);
    expect(pinToggle(["a", "b"], "c")).toEqual(["a", "b", "c"]);
    expect(pinToggle(["a", "b", "c"], "b")).toEqual(["a", "c"]);
  });
});

describe("notedRecent", () => {
  it("keeps at most the cap it is given", () => {
    expect(notedRecent(["b", "c", "d"], "a", 3)).toEqual(["a", "b", "c"]);
    expect(notedRecent(["a", "b"], "c", 0)).toEqual([]);
  });
});
