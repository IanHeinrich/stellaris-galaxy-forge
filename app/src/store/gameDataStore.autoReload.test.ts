import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AddSystemPicks } from "../generated/AddSystemPicks";
import type { GameDataChanged } from "../generated/GameDataChanged";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { ScenarioOwners } from "../generated/ScenarioOwners";
import type { SpecialSystems } from "../generated/SpecialSystems";

vi.mock("../lib/visual/textures", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/visual/textures")>();
  return { ...actual, clearTextures: vi.fn() };
});

import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import {
  armGameData,
  GALAXY_KEYS,
  listeners,
  releaseGameData,
  SPECIAL,
  SUMMARY,
} from "./gameDataFixture";
import { OPEN_RESULT, SCENARIO_OWNERS } from "./fixture";
import { clearTextures } from "../lib/visual/textures";
import { mockedIpc } from "../test/ipc";
import { flush } from "../test/flush";
import { until } from "../test/wait";
import { detail } from "../test/builders";
import { ready as readyRead, WAITING } from "../lib/read";
import { registry } from "./gameData/registryReads";
import { modifierChoice } from "./fixtures/planet";
import { useGeneratorStore } from "./gameData/generatorStore";
import { useEmpirePrecursorStore } from "./empires/empirePrecursorStore";

beforeEach(armGameData);
afterEach(releaseGameData);

describe("auto-reload", () => {
  const CHANGED: GameDataChanged = {
    registries: ["localisation"],
    version: 2,
    watch: { watching: 3, paused: false, reason: null },
    hot_file: null,
    hot_count: 0,
  };

  /** The subscription outlives a test, so each one starts without game data and so without it. */
  beforeEach(async () => {
    await useGameDataStore.getState().unload();
    vi.clearAllMocks();
  });

  /** The store subscribes once it holds game data; the watcher speaks through that handler. */
  async function ready(): Promise<(c: GameDataChanged) => void> {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    await useGameDataStore.getState().load();
    await until(() => expect(listeners.changed).not.toBeNull());
    vi.clearAllMocks();
    return listeners.changed!;
  }

  it("takes the generation and the roots under watch from the summary a sync adopts", async () => {
    mockedIpc.gameDataSummary.mockResolvedValue({
      ...SUMMARY,
      generation: 4,
      watch: { watching: 2, paused: false, reason: null },
    });
    await useGameDataStore.getState().sync();
    expect(useGameDataStore.getState().version).toBe(4);
    expect(useGameDataStore.getState().watching).toBe(2);
  });

  it("a rebuilt registry re-reads everything the load read, and leaves the textures alone", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });

    changed(CHANGED);

    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    const state = useGameDataStore.getState();
    expect(state.version).toBe(2);
    expect(state.watching).toBe(3);
    expect(state.autoReloadPaused).toBe(false);
    expect(mockedIpc.getSpecialSystems).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getStarClasses).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getScenarioOwners).toHaveBeenCalledTimes(1);
    expect(vi.mocked(clearTextures)).not.toHaveBeenCalled();
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();
  });

  it("a rebuilt graphics registry drops the textures, so the map reads them again", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });

    changed({ ...CHANGED, registries: ["graphics"] });

    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    expect(vi.mocked(clearTextures)).toHaveBeenCalledTimes(1);
  });

  it("a scenario saved into the install rereads the summary and the galaxy shapes alone", async () => {
    const changed = await ready();
    useGameDataStore.setState({ galaxyShapes: readyRead([]) });
    const summary = { ...SUMMARY, generation: 2 };
    mockedIpc.gameDataSummary.mockResolvedValue(summary);

    changed({ ...CHANGED, registries: ["galaxy_options"] });

    await until(() => expect(useGameDataStore.getState().summary).toEqual(summary));
    expect(useGameDataStore.getState().galaxyShapes).toEqual(WAITING);
    await flush();
    expect(mockedIpc.getSpecialSystems).not.toHaveBeenCalled();
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();
    expect(mockedIpc.getNames).not.toHaveBeenCalled();
  });

  it("subscribes once and drops the subscription with the game data", async () => {
    await ready();
    await useGameDataStore.getState().load();
    expect(mockedIpc.onGameDataChanged).not.toHaveBeenCalled();

    await useGameDataStore.getState().unload();
    expect(listeners.unlistenChanges).toHaveBeenCalledTimes(1);
    expect(useGameDataStore.getState().version).toBe(0);
    expect(useGameDataStore.getState().watching).toBe(0);
  });

  it("a tail still running when the game data goes away writes nothing more", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });
    let answer: (owners: ScenarioOwners | null) => void = () => {};
    mockedIpc.getScenarioOwners.mockImplementationOnce(
      () =>
        new Promise<ScenarioOwners | null>((resolve) => {
          answer = resolve;
        }),
    );

    changed(CHANGED);
    await until(() => expect(mockedIpc.getScenarioOwners).toHaveBeenCalledTimes(1));

    mockedIpc.getScenarioOwners.mockResolvedValue(null);
    await useGameDataStore.getState().unload();
    answer(SCENARIO_OWNERS);
    await flush();

    expect(useGameDataStore.getState().status).toBe("idle");
    expect(useGameDataStore.getState().scenarioOwners).toBeNull();
    expect(useGalaxyStore.getState().systems.get(1)?.owner).toBeNull();
    expect(useGalaxyStore.getState().countries.size).toBe(0);
    expect(mockedIpc.getNames).not.toHaveBeenCalledWith(GALAXY_KEYS);
  });

  it("a second rebuild supersedes the first, whose answer no longer counts", async () => {
    const changed = await ready();
    let answer: (summary: GameDataSummary) => void = () => {};
    mockedIpc.gameDataSummary
      .mockImplementationOnce(
        () =>
          new Promise<GameDataSummary>((resolve) => {
            answer = resolve;
          }),
      )
      .mockResolvedValue({ ...SUMMARY, generation: 3 });

    changed({ ...CHANGED, version: 2 });
    await until(() => expect(mockedIpc.gameDataSummary).toHaveBeenCalledTimes(1));
    changed({ ...CHANGED, version: 3 });
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));

    mockedIpc.getStarClasses.mockClear();
    answer({ ...SUMMARY, generation: 2 });
    await flush();

    expect(useGameDataStore.getState().version).toBe(3);
    expect(useGameDataStore.getState().summary?.generation).toBe(3);
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();
  });

  it.each([
    ["planet models", "getPlanetModels", "planetModels"],
    ["landscapes", "getPlanetLandscapes", "planetLandscapes"],
    ["initializers", "getInitializers", "initializers"],
    ["galaxy shapes", "getGalaxyShapes", "galaxyShapes"],
  ] as const)("drops %s read before a rebuild", async (_name, ask, field) => {
    const changed = await ready();
    let answer: (list: never[]) => void = () => {};
    mockedIpc[ask].mockImplementationOnce(
      () => new Promise<never[]>((resolve) => (answer = resolve)),
    );
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });

    const loading = useGameDataStore.getState().request(field);
    changed(CHANGED);
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    answer([]);
    await loading;

    expect(useGameDataStore.getState()[field]).toEqual(WAITING);
  });

  it("is ready only with its registries, and looks at a change that came meanwhile", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    let land!: (classes: never[]) => void;
    mockedIpc.getStarClasses.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const loading = useGameDataStore.getState().load();
    await until(() => expect(listeners.changed).not.toBeNull());
    await until(() => expect(mockedIpc.getStarClasses).toHaveBeenCalledTimes(1));
    expect(useGameDataStore.getState().status).toBe("loading");

    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 5 });
    listeners.changed!({ ...CHANGED, version: 5 });
    await flush();
    expect(mockedIpc.gameDataSummary).not.toHaveBeenCalled();

    land([]);
    await loading;
    expect(useGameDataStore.getState().status).toBe("ready");
    await until(() => expect(useGameDataStore.getState().summary?.generation).toBe(5));
    expect(mockedIpc.getStarClasses).toHaveBeenCalledTimes(2);
  });

  it("answers what waited for a list with the one the rebuild gives", async () => {
    const changed = await ready();
    mockedIpc.getModifierChoices.mockReturnValueOnce(new Promise(() => undefined));
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });
    const choices = registry("modifierChoices");
    await flush();
    mockedIpc.getModifierChoices.mockResolvedValue([]);
    changed(CHANGED);
    expect(await choices).toEqual([]);
    expect(mockedIpc.getModifierChoices).toHaveBeenCalledTimes(2);
  });

  /** A reply that waits until the test lands it. */
  function held<T>() {
    let land!: (value: T) => void;
    const reply = new Promise<T>((resolve) => (land = resolve));
    return { reply, land };
  }

  it("gives no list read before the change, even where another can't be read", async () => {
    const changed = await ready();
    const old = [modifierChoice("mineral_poor", "Mineral Poor", {})];
    mockedIpc.getModifierChoices.mockResolvedValueOnce(old).mockResolvedValue([]);
    expect(await registry("modifierChoices")).toEqual(old);
    mockedIpc.getDeposits.mockRejectedValueOnce(new Error("busy"));
    const summary = held<GameDataSummary>();
    mockedIpc.gameDataSummary.mockReturnValueOnce(summary.reply);

    changed({ ...CHANGED, registries: ["modifiers"] });
    expect(useGameDataStore.getState().modifierChoices).toEqual(WAITING);
    expect(await registry("modifierChoices")).toEqual([]);

    summary.land({ ...SUMMARY, generation: 2 });
    await flush();
    expect(useGameDataStore.getState().deposits.size, "the one that couldn't be read").toBe(1);
    expect(useGameDataStore.getState().modifierChoices).toEqual(readyRead([]));
  });

  it("does the work of a change overtaken by a saved scenario", async () => {
    const changed = await ready();
    const first = held<GameDataSummary>();
    mockedIpc.gameDataSummary
      .mockReturnValueOnce(first.reply)
      .mockResolvedValue({ ...SUMMARY, generation: 3 });
    changed({ ...CHANGED, registries: ["deposits", "graphics"] });
    changed({ ...CHANGED, version: 3, registries: ["galaxy_options"] });

    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    first.land({ ...SUMMARY, generation: 2 });
    await flush();
    expect(useGameDataStore.getState().summary?.generation).toBe(3);
    expect(mockedIpc.getDeposits).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getSpecialSystems).toHaveBeenCalledTimes(1);
    expect(vi.mocked(clearTextures)).toHaveBeenCalledTimes(1);
  });

  it("drops the textures of a graphics change overtaken by a script edit, once", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary
      .mockReturnValueOnce(new Promise(() => undefined))
      .mockResolvedValue({ ...SUMMARY, generation: 3 });
    changed({ ...CHANGED, registries: ["graphics"] });
    changed({ ...CHANGED, version: 3, registries: ["deposits"] });
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    expect(vi.mocked(clearTextures)).toHaveBeenCalledTimes(1);

    changed({ ...CHANGED, version: 4, registries: ["deposits"] });
    await until(() => expect(mockedIpc.getDeposits).toHaveBeenCalledTimes(2));
    await flush();
    expect(vi.mocked(clearTextures)).toHaveBeenCalledTimes(1);
  });

  it("reads the document again for a change overtaken while it did", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 3 });
    mockedIpc.getSpecialSystems
      .mockReturnValueOnce(new Promise(() => undefined))
      .mockResolvedValue({ ...SPECIAL, counts: [] });
    changed(CHANGED);
    await until(() => expect(mockedIpc.getSpecialSystems).toHaveBeenCalledTimes(1));
    changed({ ...CHANGED, version: 3, registries: ["galaxy_options"] });

    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    expect(useGameDataStore.getState().counts).toEqual([]);
    expect(useGameDataStore.getState().specialPending).toBe(false);
  });

  it("finishes a load overtaken by a scenario saved while it ran", async () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    const stars = held<never[]>();
    mockedIpc.getStarClasses.mockReturnValueOnce(stars.reply);
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 5 });
    const loading = useGameDataStore.getState().load();
    await until(() => expect(listeners.changed).not.toBeNull());
    listeners.changed!({ ...CHANGED, version: 5, registries: ["galaxy_options"] });
    stars.land([]);
    await loading;
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    expect(useGameDataStore.getState().special.size).toBe(1);
    expect(useGameDataStore.getState().summary?.generation).toBe(5);
  });

  it("keeps what is asked for after the version goes up until its answer lands", async () => {
    const changed = await ready();
    const summary = held<GameDataSummary>();
    const picks = held<AddSystemPicks>();
    const planets = held<never[]>();
    mockedIpc.gameDataSummary.mockReturnValueOnce(summary.reply);
    mockedIpc.getAddSystemPicks.mockReturnValueOnce(picks.reply);
    mockedIpc.getPrecursorPlanets.mockReturnValueOnce(planets.reply);

    changed(CHANGED);
    useGeneratorStore.getState().refreshPicks();
    useEmpirePrecursorStore.getState().requestPlanets(1, "precursor_1");
    summary.land({ ...SUMMARY, generation: 2 });
    await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(GALAXY_KEYS));
    picks.land({ star_classes: [], special: [] } as never);
    planets.land([]);
    await flush();
    expect(useGeneratorStore.getState().picks.kind).toBe("ready");
    expect([...useEmpirePrecursorStore.getState().planets.values()]).toEqual([readyRead([])]);
  });

  it("an abandoned tail leaves no spinner behind", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });
    let answer: (systems: SpecialSystems) => void = () => {};
    mockedIpc.getSpecialSystems.mockImplementationOnce(
      () =>
        new Promise<SpecialSystems>((resolve) => {
          answer = resolve;
        }),
    );

    changed(CHANGED);
    await until(() => expect(useGameDataStore.getState().specialPending).toBe(true));

    mockedIpc.loadGameData.mockRejectedValueOnce({ kind: "no_install", message: detail("nope") });
    await useGameDataStore.getState().load();
    answer(SPECIAL);
    await flush();

    expect(useGameDataStore.getState().status).toBe("error");
    expect(useGameDataStore.getState().specialPending).toBe(false);
  });

  it("the load's own tail stops writing once the game data is unloaded", async () => {
    await ready();
    let answer: (owners: ScenarioOwners | null) => void = () => {};
    mockedIpc.getScenarioOwners.mockImplementationOnce(
      () =>
        new Promise<ScenarioOwners | null>((resolve) => {
          answer = resolve;
        }),
    );

    const loading = useGameDataStore.getState().load();
    await until(() => expect(useGameDataStore.getState().scenarioOwnersPending).toBe(true));

    mockedIpc.getScenarioOwners.mockResolvedValue(null);
    await useGameDataStore.getState().unload();
    answer(SCENARIO_OWNERS);
    await loading;
    await flush();

    expect(useGameDataStore.getState().scenarioOwners).toBeNull();
    expect(useGameDataStore.getState().scenarioOwnersPending).toBe(false);
    expect(useGalaxyStore.getState().systems.get(1)?.owner).toBeNull();
    expect(useGalaxyStore.getState().countries.size).toBe(0);
  });

  it("a page reload adopts a watcher the breaker had already paused", async () => {
    mockedIpc.gameDataSummary.mockResolvedValue({
      ...SUMMARY,
      watch: { watching: 2, paused: true, reason: null },
    });
    await useGameDataStore.getState().sync();
    expect(useGameDataStore.getState().autoReloadPaused).toBe(true);
    expect(useGameDataStore.getState().hotFile).toBeNull();
  });

  it("carries the watcher's reason from the summary a load takes", async () => {
    mockedIpc.loadGameData.mockResolvedValueOnce({
      ...SUMMARY,
      generation: 1,
      watch: {
        watching: 1,
        paused: false,
        reason: detail("could not watch C:/mods/gone: not found"),
      },
    });
    await useGameDataStore.getState().load();

    const state = useGameDataStore.getState();
    expect(state.watching).toBe(1);
    expect(state.watchReason).toEqual(detail("could not watch C:/mods/gone: not found"));
    expect(state.summary?.watch.reason).toEqual(detail("could not watch C:/mods/gone: not found"));
  });

  it("an event no newer than what the store has seen is a duplicate", async () => {
    const changed = await ready();
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, generation: 2 });

    changed(CHANGED);
    await until(() => expect(mockedIpc.getStarClasses).toHaveBeenCalledTimes(1));

    vi.clearAllMocks();
    changed(CHANGED);
    await flush();
    expect(mockedIpc.gameDataSummary).not.toHaveBeenCalled();
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();
    expect(useGameDataStore.getState().version).toBe(2);
  });

  it("a subscription the bridge refused is not held, and the unload still runs", async () => {
    mockedIpc.onGameDataChanged.mockRejectedValueOnce({
      kind: "ipc",
      message: detail("the bridge is gone"),
    });
    await useGameDataStore.getState().load();
    const why = () => useGameDataStore.getState().problems.get("watcher")?.message;
    await until(() => expect(why()).toBe("the bridge is gone"));

    await useGameDataStore.getState().unload();
    expect(mockedIpc.unloadGameData).toHaveBeenCalledTimes(1);
    expect(useGameDataStore.getState().status).toBe("idle");
    expect(why()).toBeUndefined();
  });

  it("a pause names the hot file and asks for nothing; resuming clears it", async () => {
    const changed = await ready();

    changed({
      registries: [],
      version: 2,
      watch: { watching: 3, paused: true, reason: null },
      hot_file: "C:/mods/1/common/country_types/00_country_types.txt",
      hot_count: 10,
    });

    const paused = useGameDataStore.getState();
    expect(paused.autoReloadPaused).toBe(true);
    expect(paused.hotFile).toBe("C:/mods/1/common/country_types/00_country_types.txt");
    expect(paused.hotCount).toBe(10);
    expect(mockedIpc.getStarClasses).not.toHaveBeenCalled();

    await useGameDataStore.getState().resumeAutoReload();
    expect(mockedIpc.resumeAutoReload).toHaveBeenCalledTimes(1);

    changed({
      registries: [],
      version: 2,
      watch: { watching: 3, paused: false, reason: null },
      hot_file: null,
      hot_count: 0,
    });
    expect(useGameDataStore.getState().autoReloadPaused).toBe(false);
    expect(useGameDataStore.getState().hotFile).toBeNull();
    expect(useGameDataStore.getState().hotCount).toBe(0);
  });
});
