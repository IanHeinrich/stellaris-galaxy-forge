import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Progress } from "../generated/Progress";
import type { ScenarioOwners } from "../generated/ScenarioOwners";
import type { SpecialSystems } from "../generated/SpecialSystems";

vi.mock("../lib/visual/textures", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/visual/textures")>();
  return { ...actual, clearTextures: vi.fn() };
});

import { templateKey } from "../lib/names";
import { SCENARIO_CAPABILITIES } from "../generated/constants";
import { useDetailsStore } from "./detailsStore";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import {
  armGameData,
  GALAXY_KEYS,
  listeners,
  releaseGameData,
  RIHINAR,
  SPECIAL,
  SUMMARY,
} from "./gameDataFixture";
import { OPEN_RESULT, SCENARIO_BYPASSES, SCENARIO_OWNERS, TERRITORY } from "./fixture";
import { clearTextures } from "../lib/visual/textures";
import { mockedIpc } from "../test/ipc";
import { flush } from "../test/flush";
import { until } from "../test/wait";
import { detail } from "../test/builders";
import { ready, WAITING, failed } from "../lib/read";

beforeEach(armGameData);
afterEach(releaseGameData);

describe("load", () => {
  it("sets the summary, loads the registries and names, and reports progress meanwhile", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    const p = useGameDataStore.getState().load();
    await until(() => expect(listeners.progress).not.toBeNull());
    expect(useGameDataStore.getState().status).toBe("loading");
    const progress: Progress = { phase: "definitions", fraction: 0.4 };
    listeners.progress!(progress);
    expect(useGameDataStore.getState().progress).toEqual(progress);
    await p;

    const state = useGameDataStore.getState();
    expect(state.status).toBe("ready");
    expect(state.summary).toBe(SUMMARY);
    expect(state.progress).toBeNull();
    expect(state.error).toBeNull();
    expect(listeners.unlisten).toHaveBeenCalledTimes(1);
    expect(mockedIpc.loadGameData).toHaveBeenCalledWith(undefined, undefined, "english");

    expect(state.starClasses.get("sc_g")?.texture_key).toBe("star_class:g");
    expect(state.mapColors.get("red")?.map).toBe("#ff0000");
    expect(state.flagParts.emblems[0]?.name).toBe("pointy");
    expect(state.flagParts.backgrounds[0]?.file).toBe("flag_bg_plain.dds");
    expect(state.planetClasses.get("pc_continental")?.habitable).toBe(true);
    expect(state.deposits.get("d_minerals_5")?.produces).toEqual([["minerals", 5]]);
    expect(state.bypasses.get("gateway")?.icon_frame).toBe(25);
    expect(state.bypasses.get("relay_bypass")?.icon_frame).toBeNull();
    expect(state.starbaseLevels.get("starbase_outpost")?.icon_frame).toBe(1);
    expect(state.megastructureTypes.get("think_tank_3")?.entity_offset).toEqual([0, -20]);
    expect(state.shipSizes.get("corvette")?.icon).toBe("ship_size_military_1");
    expect(useDetailsStore.getState().resourceIcons.get("energy")).toBe(
      "sprite:GFX_resource_energy",
    );
    expect(state.countryTypes.get("amoeba")?.is_space_critter).toBe(true);

    expect(state.special.get(4)?.primary).toBe("landmark");
    expect(state.counts).toEqual(SPECIAL.counts);
    expect(state.specialWithGameData).toBe(true);

    expect(mockedIpc.getNames.mock.calls).toEqual([[["special_init_01_NAME"]], [GALAXY_KEYS]]);
    expect(state.displayNameOf("NAME_Sol")).toBe("Sol");
    expect(state.displayNameOf("NAME_Nowhere")).toBeUndefined();
  });

  it("skips the special systems and names when no save is open", async () => {
    await useGameDataStore.getState().load();
    expect(useGameDataStore.getState().status).toBe("ready");
    expect(mockedIpc.getSpecialSystems).not.toHaveBeenCalled();
    expect(mockedIpc.getNames).not.toHaveBeenCalled();
    expect(useGameDataStore.getState().special.size).toBe(0);
  });

  it("a rejection sets the error state and keeps the message", async () => {
    mockedIpc.loadGameData.mockRejectedValueOnce({
      kind: "no_install",
      message: detail("no Stellaris install found; searched C:/Steam, D:/Steam"),
    });
    await useGameDataStore.getState().load();
    const state = useGameDataStore.getState();
    expect(state.status).toBe("error");
    expect(state.error).toBe("no Stellaris install found; searched C:/Steam, D:/Steam");
    expect(state.summary).toBeNull();
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();
    expect(listeners.unlisten).toHaveBeenCalledTimes(1);
  });

  it("remembers a given install path and reuses it when none is given", async () => {
    await useGameDataStore.getState().load("D:/Games/Stellaris");
    expect(mockedIpc.loadGameData).toHaveBeenLastCalledWith(
      "D:/Games/Stellaris",
      undefined,
      "english",
    );
    expect(listeners.storage.get("sgf.installPath")).toBe("D:/Games/Stellaris");

    useGameDataStore.setState({ ...useGameDataStore.getInitialState() });
    await useGameDataStore.getState().load();
    expect(mockedIpc.loadGameData).toHaveBeenLastCalledWith(
      "D:/Games/Stellaris",
      undefined,
      "english",
    );
  });

  it("a failed load does not remember the path", async () => {
    mockedIpc.loadGameData.mockRejectedValueOnce({ kind: "no_install", message: detail("nope") });
    await useGameDataStore.getState().load("D:/Nowhere");
    expect(listeners.storage.has("sgf.installPath")).toBe(false);
  });
});

describe("sync", () => {
  it("adopts game data the backend already holds and loads the registries and names", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    mockedIpc.gameDataSummary.mockResolvedValue(SUMMARY);
    await useGameDataStore.getState().sync();

    const state = useGameDataStore.getState();
    expect(state.status).toBe("ready");
    expect(state.summary).toBe(SUMMARY);
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();
    expect(mockedIpc.getStarClasses).toHaveBeenCalledTimes(1);
    expect(state.specialWithGameData).toBe(true);
    expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS);
    expect(vi.mocked(clearTextures)).toHaveBeenCalledTimes(1);
  });

  it("stays idle when the backend holds none", async () => {
    mockedIpc.gameDataSummary.mockResolvedValue(null);
    await useGameDataStore.getState().sync();
    expect(useGameDataStore.getState().status).toBe("idle");
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();
  });
});

describe("fetchNames", () => {
  it("is a no-op without game data", async () => {
    await useGameDataStore.getState().fetchNames(["NAME_Sol"]);
    expect(mockedIpc.getNames).not.toHaveBeenCalled();
  });

  it("dedupes known keys and batches at most 500 per call", async () => {
    await useGameDataStore.getState().load();
    const keys = Array.from({ length: 1200 }, (_, i) => `NAME_${i}`);
    await useGameDataStore.getState().fetchNames(keys);
    expect(mockedIpc.getNames).toHaveBeenCalledTimes(3);
    expect(mockedIpc.getNames.mock.calls.map(([k]) => k.length)).toEqual([500, 500, 200]);
    expect(useGameDataStore.getState().names.size).toBe(1200);

    mockedIpc.getNames.mockClear();
    await useGameDataStore.getState().fetchNames([...keys.slice(0, 10), "NAME_new", "NAME_new"]);
    expect(mockedIpc.getNames).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getNames).toHaveBeenCalledWith(["NAME_new"]);
    expect(useGameDataStore.getState().displayNameOf("NAME_new")).toBe("new");
  });

  it("asks once for a key the game has no name for, and leaves it to the reader's fallback", async () => {
    await useGameDataStore.getState().load();
    mockedIpc.getNames.mockResolvedValue({});
    await useGameDataStore.getState().fetchNames(["NOPE"]);
    await useGameDataStore.getState().fetchNames(["NOPE"]);
    expect(mockedIpc.getNames).toHaveBeenCalledTimes(1);
    expect(useGameDataStore.getState().displayNameOf("NOPE") ?? "fallback").toBe("fallback");

    await useGameDataStore.getState().load();
    mockedIpc.getNames.mockClear();
    await useGameDataStore.getState().fetchNames(["NOPE"]);
    expect(mockedIpc.getNames).toHaveBeenCalledWith(["NOPE"]);
  });

  it("keeps the same names when an answer adds none, so nothing draws again", async () => {
    await useGameDataStore.getState().load();
    await useGameDataStore.getState().fetchNames(["NAME_Sol"]);
    const { names } = useGameDataStore.getState();
    mockedIpc.getNames.mockResolvedValue({});
    await useGameDataStore.getState().fetchNames(["NAME_Sol", "NOPE"]);
    expect(useGameDataStore.getState().names).toBe(names);
  });
});

describe("resolveNames", () => {
  const country = (n: number) => ({
    key: "%ADJECTIVE%",
    literal: false,
    variables: [{ name: "adjective", value: { key: `SPEC_${n}`, literal: false, variables: [] } }],
  });

  it("resolves without game data too, since the backend stands in for a template", async () => {
    await useGameDataStore.getState().resolveNames([country(0)]);
    expect(mockedIpc.resolveNames).toHaveBeenCalledWith([country(0)]);
  });

  it("asks again for a batch the backend refused", async () => {
    await useGameDataStore.getState().load();
    mockedIpc.resolveNames.mockRejectedValueOnce({
      kind: "ipc",
      message: detail("the bridge is gone"),
    });
    await useGameDataStore.getState().resolveNames([country(3001)]);
    expect(useGameDataStore.getState().problems.get("names")?.message).toBe("the bridge is gone");

    await useGameDataStore.getState().resolveNames([country(3001)]);
    expect(useGameDataStore.getState().problems.size).toBe(0);
    expect(useGameDataStore.getState().names.get(templateKey(country(3001)))).toBe("SPEC_3001");
  });

  it("a fresh load resolves everything again, so another install leaves no stale text", async () => {
    await useGameDataStore.getState().load();
    await useGameDataStore.getState().resolveNames([country(4001)]);
    const name = () => useGameDataStore.getState().names.get(templateKey(country(4001)));
    expect(name()).toBe("SPEC_4001");

    mockedIpc.resolveNames.mockClear();
    mockedIpc.resolveNames.mockResolvedValue(["Other install"]);
    await useGameDataStore.getState().load("D:/Other/Stellaris");
    await until(() => expect(name()).toBe("Other install"));
    expect(mockedIpc.resolveNames.mock.calls).toEqual([[[country(4001)]]]);
  });

  it("caches by template, asks once, and batches at most 500 per call", async () => {
    await useGameDataStore.getState().load();
    const names = Array.from({ length: 1200 }, (_, i) => country(i));
    await useGameDataStore.getState().resolveNames(names);
    expect(mockedIpc.resolveNames).toHaveBeenCalledTimes(3);
    expect(mockedIpc.resolveNames.mock.calls.map(([n]) => n.length)).toEqual([500, 500, 200]);
    expect(useGameDataStore.getState().names.get(templateKey(country(7)))).toBe("SPEC_7");

    mockedIpc.resolveNames.mockClear();
    await useGameDataStore.getState().resolveNames([country(7), country(1200), country(1200)]);
    expect(mockedIpc.resolveNames).toHaveBeenCalledTimes(1);
    expect(mockedIpc.resolveNames).toHaveBeenCalledWith([country(1200)]);
  });

  it("requestName resolves the names a render asked for together", async () => {
    await useGameDataStore.getState().load();
    useGameDataStore.getState().requestName(country(2001));
    useGameDataStore.getState().requestName(country(2002));
    useGameDataStore.getState().requestName(country(2001));
    expect(mockedIpc.resolveNames).not.toHaveBeenCalled();

    await until(() =>
      expect(useGameDataStore.getState().names.get(templateKey(country(2002)))).toBe("SPEC_2002"),
    );
    expect(mockedIpc.resolveNames).toHaveBeenCalledTimes(1);
    expect(mockedIpc.resolveNames).toHaveBeenCalledWith([country(2001), country(2002)]);
  });
});

describe("names the game data no longer wants", () => {
  const template = (n: number) => ({
    key: "%ADJECTIVE%",
    literal: false,
    variables: [{ name: "adjective", value: { key: `SPEC_${n}`, literal: false, variables: [] } }],
  });

  it("an answer that lands after an unload writes nothing and reports nothing", async () => {
    await useGameDataStore.getState().load();
    let finishKeys!: (names: Record<string, string>) => void;
    let finishTemplates!: (names: string[]) => void;
    mockedIpc.getNames.mockReturnValueOnce(new Promise((resolve) => (finishKeys = resolve)));
    mockedIpc.resolveNames.mockReturnValueOnce(
      new Promise((resolve) => (finishTemplates = resolve)),
    );
    const fetching = useGameDataStore.getState().fetchNames(["NAME_Sol"]);
    const resolving = useGameDataStore.getState().resolveNames([template(9001)]);

    await useGameDataStore.getState().unload();
    finishKeys({ NAME_Sol: "Sol" });
    finishTemplates(["Solarian"]);
    await Promise.all([fetching, resolving]);

    const state = useGameDataStore.getState();
    expect(state.names.size).toBe(0);
    expect(state.error).toBeNull();
  });

  it("a batch the backend refuses after an unload leaves no error behind", async () => {
    await useGameDataStore.getState().load();
    let refuse!: (e: unknown) => void;
    mockedIpc.getNames.mockReturnValueOnce(new Promise((_resolve, reject) => (refuse = reject)));
    const fetching = useGameDataStore.getState().fetchNames(["NAME_Sol"]);

    await useGameDataStore.getState().unload();
    refuse({ kind: "no_game_data", message: detail("not loaded") });
    await fetching;

    expect(useGameDataStore.getState().error).toBeNull();
    expect(useGameDataStore.getState().problems.size).toBe(0);
  });
});

describe("initializers", () => {
  const INITIALIZERS = [
    {
      name: "sol_system",
      source: "C:/Stellaris/common/solar_system_initializers/sol_initializers.txt",
      display_name: null,
      class: "rl_starting_stars",
      star_class: "sc_g",
      usage: "misc_system_init",
      empire_spawn: false,
      max_instances: null,
      flags: [],
      countries: [],
      spawns: [],
      planets: [],
      planet_count: 0,
    },
    {
      name: "hole_init",
      source: "C:/Stellaris/common/solar_system_initializers/distant_stars_initializers.txt",
      display_name: null,
      class: "sc_black_hole",
      star_class: "sc_black_hole",
      usage: "misc_system_init",
      empire_spawn: false,
      max_instances: null,
      flags: [],
      countries: [],
      spawns: [],
      planets: [],
      planet_count: 0,
    },
  ];

  it("is a no-op without game data", async () => {
    await useGameDataStore.getState().request("initializers");
    expect(mockedIpc.getInitializers).not.toHaveBeenCalled();
    expect(useGameDataStore.getState().initializers).toEqual(WAITING);
  });

  it("reads them once on first use and drops them on unload", async () => {
    mockedIpc.getInitializers.mockResolvedValue(INITIALIZERS);
    await useGameDataStore.getState().load();
    expect(useGameDataStore.getState().initializers).toEqual(WAITING);
    expect(mockedIpc.getInitializers).not.toHaveBeenCalled();

    await Promise.all([
      useGameDataStore.getState().request("initializers"),
      useGameDataStore.getState().request("initializers"),
    ]);
    await useGameDataStore.getState().request("initializers");
    expect(mockedIpc.getInitializers).toHaveBeenCalledTimes(1);
    expect(useGameDataStore.getState().initializers).toEqual(ready(INITIALIZERS));

    await useGameDataStore.getState().unload();
    expect(useGameDataStore.getState().initializers).toEqual(WAITING);
  });

  it("a scenario reads them as it loads", async () => {
    mockedIpc.getInitializers.mockResolvedValue(INITIALIZERS);
    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await useGameDataStore.getState().load();
    await until(() =>
      expect(useGameDataStore.getState().initializers).toEqual(ready(INITIALIZERS)),
    );
  });

  it("asks once when they can't be read, and again when asked or reloaded", async () => {
    mockedIpc.getInitializers.mockRejectedValue(new Error("busy"));
    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await useGameDataStore.getState().load();
    await until(() => expect(useGameDataStore.getState().initializers).toEqual(failed("busy")));
    await flush();
    expect(mockedIpc.getInitializers).toHaveBeenCalledTimes(1);
    expect(useGameDataStore.getState().error).toBeNull();
    expect(useGameDataStore.getState().problems.size).toBe(0);

    mockedIpc.getInitializers.mockResolvedValue(INITIALIZERS);
    const again = useGameDataStore.getState().request("initializers");
    expect(useGameDataStore.getState().initializers).toEqual(WAITING);
    await again;
    expect(useGameDataStore.getState().initializers).toEqual(ready(INITIALIZERS));
  });

  it("another install reads them again", async () => {
    mockedIpc.getInitializers.mockResolvedValue(INITIALIZERS);
    await useGameDataStore.getState().load();
    await useGameDataStore.getState().request("initializers");

    await useGameDataStore.getState().load("D:/Other/Stellaris");
    expect(useGameDataStore.getState().initializers).toEqual(WAITING);
    await useGameDataStore.getState().request("initializers");
    expect(mockedIpc.getInitializers).toHaveBeenCalledTimes(2);
  });
});

describe("unload", () => {
  it("resets to idle and re-classifies the open save without game data", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await useGameDataStore.getState().load();
    mockedIpc.getSpecialSystems.mockClear();
    mockedIpc.getSpecialSystems.mockResolvedValueOnce({ ...SPECIAL, with_game_data: false });

    await useGameDataStore.getState().unload();

    const state = useGameDataStore.getState();
    expect(mockedIpc.unloadGameData).toHaveBeenCalledTimes(1);
    expect(state.status).toBe("idle");
    expect(state.summary).toBeNull();
    expect(state.names.size).toBe(0);
    expect(state.starClasses.size).toBe(0);
    expect(state.deposits.size).toBe(0);
    expect(state.megastructureTypes.size).toBe(0);
    expect(mockedIpc.getSpecialSystems).toHaveBeenCalledTimes(1);
    expect(state.specialWithGameData).toBe(false);
    expect(state.special.size).toBe(1);
  });
});

describe("save hooks", () => {
  it("onDocumentOpened classifies the save and fetches its names when ready", async () => {
    await useGameDataStore.getState().load();
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useDetailsStore.setState({ version: 0 });

    useGameDataStore.getState().onDocumentOpened();
    await until(() => expect(useGameDataStore.getState().special.size).toBe(1));
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    expect(useDetailsStore.getState().version).toBe(1);
  });

  it("onDocumentOpened resolves each country's name template and keeps the key fetch to systems and nebulae", async () => {
    await useGameDataStore.getState().load();
    useGalaxyStore.getState().load({ ...OPEN_RESULT.galaxy, countries: [RIHINAR] });

    useGameDataStore.getState().onDocumentOpened();
    await until(() => expect(mockedIpc.resolveNames).toHaveBeenCalledWith([RIHINAR.name]));
    expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS);
    expect(mockedIpc.getNames.mock.calls.flat(2)).not.toContain(RIHINAR.name.key);
    expect(useGameDataStore.getState().names.get(templateKey(RIHINAR.name))).toBe(
      "SPEC_RihiNar Sovereignty",
    );
  });

  it("onDocumentOpened without game data only classifies by flags", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useGameDataStore.getState().onDocumentOpened();
    await until(() => expect(mockedIpc.getSpecialSystems).toHaveBeenCalledTimes(1));
    expect(mockedIpc.getNames).not.toHaveBeenCalled();
  });

  it("onDocumentOpened resolves once the owners pass settles, and settles even when it fails", async () => {
    await useGameDataStore.getState().load();
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    let resolveOwners!: (owners: ScenarioOwners | null) => void;
    mockedIpc.getScenarioOwners.mockImplementationOnce(
      () => new Promise<ScenarioOwners | null>((resolve) => (resolveOwners = resolve)),
    );

    let settled = false;
    const p = useGameDataStore
      .getState()
      .onDocumentOpened()
      .then(() => (settled = true));
    await flush();
    expect(settled).toBe(false);

    resolveOwners(null);
    await p;
    expect(settled).toBe(true);

    mockedIpc.getScenarioOwners.mockRejectedValueOnce({ kind: "ipc", message: detail("boom") });
    await expect(useGameDataStore.getState().onDocumentOpened()).resolves.toBeUndefined();
  });

  it("keeps the newest answer when an older one lands after it", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    let landOld!: (systems: SpecialSystems) => void;
    let landNew!: (systems: SpecialSystems) => void;
    mockedIpc.getSpecialSystems
      .mockReturnValueOnce(new Promise((resolve) => (landOld = resolve)))
      .mockReturnValueOnce(new Promise((resolve) => (landNew = resolve)));
    const old = useGameDataStore.getState().refreshSpecial();
    const newer = useGameDataStore.getState().refreshSpecial();
    landOld({ ...SPECIAL, systems: [] });
    await old;
    expect(useGameDataStore.getState().specialPending, "the newer one is on its way").toBe(true);

    landNew(SPECIAL);
    await newer;
    expect(useGameDataStore.getState().special.size).toBe(1);
    expect(useGameDataStore.getState().specialPending).toBe(false);
  });

  it("drops an answer for a document closed since", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    let land!: (systems: SpecialSystems) => void;
    mockedIpc.getSpecialSystems.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const reading = useGameDataStore.getState().refreshSpecial();
    useGameDataStore.getState().onDocumentClosed();
    land(SPECIAL);
    await reading;
    expect(useGameDataStore.getState().special.size).toBe(0);
  });

  it("onDocumentClosed drops the special systems and keeps the game data", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await useGameDataStore.getState().load();
    expect(useGameDataStore.getState().special.size).toBe(1);

    useGameDataStore.getState().onDocumentClosed();
    const state = useGameDataStore.getState();
    expect(state.special.size).toBe(0);
    expect(state.counts).toEqual([]);
    expect(state.status).toBe("ready");
    expect(state.names.size).toBeGreaterThan(0);
  });
});

describe("scenario owners", () => {
  it("hands the scripted ownership and bypasses to the galaxy and takes them back on unload", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    mockedIpc.getScenarioOwners.mockResolvedValue(SCENARIO_OWNERS);
    mockedIpc.getScenarioBypasses.mockResolvedValue(SCENARIO_BYPASSES);

    await useGameDataStore.getState().load();

    expect(useGameDataStore.getState().scenarioBypasses, "bypasses read").toBe(SCENARIO_BYPASSES);
    expect(useGameDataStore.getState().scenarioOwners).toBe(SCENARIO_OWNERS);
    expect(useGameDataStore.getState().scenarioOwnersPending).toBe(false);
    expect(useGalaxyStore.getState().systems.get(1)?.owner).toBe(TERRITORY.id);
    expect(useGalaxyStore.getState().systems.get(2)?.owner).toBe(TERRITORY.id);
    expect(useGalaxyStore.getState().countries.get(TERRITORY.id)).toBe(TERRITORY);

    mockedIpc.getScenarioOwners.mockResolvedValue(null);
    mockedIpc.getScenarioBypasses.mockResolvedValue(null);
    await useGameDataStore.getState().unload();

    expect(useGameDataStore.getState().scenarioBypasses, "bypasses dropped").toBeNull();
    expect(useGameDataStore.getState().scenarioOwners).toBeNull();
    expect(useGalaxyStore.getState().systems.get(1)?.owner).toBeNull();
    expect(useGalaxyStore.getState().countries.size).toBe(0);
  });

  it("reads them again when a document opens, and asks for nothing without one", async () => {
    mockedIpc.getScenarioOwners.mockResolvedValue(SCENARIO_OWNERS);
    await useGameDataStore.getState().load();
    expect(mockedIpc.getScenarioOwners).not.toHaveBeenCalled();

    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useGameDataStore.getState().onDocumentOpened();

    await until(() => expect(useGameDataStore.getState().scenarioOwners).toBe(SCENARIO_OWNERS));
    expect(useGalaxyStore.getState().systems.get(1)?.owner).toBe(TERRITORY.id);
  });
});

describe("an install picked while another load is out", () => {
  const PICKED = "D:/Stellaris";
  const { load } = useGameDataStore.getState();

  it.each([
    { name: "lands", end: (out: { land(s: typeof SUMMARY): void }) => out.land(SUMMARY) },
    { name: "fails", end: (_: unknown, fail: () => void) => fail() },
  ])("is loaded and remembered once that load $name", async ({ end }) => {
    let land: (summary: typeof SUMMARY) => void = () => undefined;
    let fail: () => void = () => undefined;
    mockedIpc.loadGameData.mockReturnValueOnce(
      new Promise((resolve, reject) => {
        land = resolve;
        fail = () => reject(new Error("no install"));
      }),
    );
    const first = load();
    await until(() => expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(1));
    await load(PICKED);
    expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(1);

    end({ land }, fail);
    await first;
    expect(mockedIpc.loadGameData.mock.calls.map(([install]) => install)).toEqual([
      undefined,
      PICKED,
    ]);
    expect(useGameDataStore.getState()).toMatchObject({ status: "ready", installPath: PICKED });
  });
});
