import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../lib/visual/textures", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../../lib/visual/textures")>();
  return { ...actual, clearTextures: vi.fn() };
});

import * as ipc from "../../api/ipc";
import { depositTypeView } from "../fixture";
import { armGameData, releaseGameData } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { usePlanetDataStore } from "./planetDataStore";
import { flush } from "../../test/flush";

const getDepositTypes = vi.mocked(ipc.getDepositTypes);
const planetData = () => usePlanetDataStore.getState();
const GLACIER = ["d_massive_glacier"];
const NONE = { deposits: [], modifiers: [], colonyTypes: [], anomalies: [], digSites: [] };
const keys = (deposits: string[]) => ({ ...NONE, deposits });

beforeEach(async () => {
  armGameData();
  await useGameDataStore.getState().load();
  getDepositTypes.mockImplementation(async (keys) => keys.map((key) => depositTypeView(key)));
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
});

afterEach(() => {
  releaseGameData();
  vi.restoreAllMocks();
});

describe("the planet page's game data", () => {
  it("asks once for a key, and again after a read of it failed", async () => {
    getDepositTypes.mockRejectedValueOnce({ kind: "internal", message: "read failed" });
    planetData().request(keys(GLACIER));
    await flush();
    expect(planetData().depositTypes.size).toBe(0);
    expect(useGameDataStore.getState().problems.size).toBe(0);

    planetData().request(keys(GLACIER));
    await flush();
    expect(planetData().depositTypes.has("d_massive_glacier")).toBe(true);

    planetData().request(keys(GLACIER));
    expect(getDepositTypes).toHaveBeenCalledTimes(2);
  });

  it("keeps what it read until the reloaded game data answers, and drops what that has none of", async () => {
    planetData().request(keys(GLACIER));
    await flush();
    const before = planetData().generation;

    const read = planetData().depositTypes.get("d_massive_glacier");
    await useGameDataStore.getState().load();
    expect(planetData().depositTypes.get("d_massive_glacier")).toBe(read);
    expect(planetData().generation).toBeGreaterThan(before);

    getDepositTypes.mockResolvedValueOnce([]);
    planetData().request(keys(GLACIER));
    await flush();
    expect(planetData().depositTypes.size).toBe(0);
    expect(getDepositTypes).toHaveBeenCalledTimes(2);
  });

  it("forgets what it read with the game data", async () => {
    planetData().request(keys(GLACIER));
    await flush();
    await useGameDataStore.getState().unload();
    expect(planetData().depositTypes.size).toBe(0);
  });

  it("reads the anomaly and dig site lists once, whatever categories and types the pages show", async () => {
    const anomalies = vi.mocked(ipc.getAnomalyChoices);
    const sites = vi.mocked(ipc.getDigSiteChoices);
    anomalies.mockResolvedValue([
      { key: "time_loop_world", name: "Time Loop", level: 8, description: "Again.", usual: false },
    ]);
    sites.mockResolvedValue([]);
    planetData().request(NONE);
    expect(anomalies).not.toHaveBeenCalled();

    planetData().request({ ...NONE, anomalies: ["time_loop_world"], digSites: ["site_a"] });
    planetData().request({ ...NONE, anomalies: ["no_such_category"], digSites: ["site_b"] });
    await flush();
    expect(planetData().anomalies.get("time_loop_world")?.description).toBe("Again.");
    expect(anomalies).toHaveBeenCalledTimes(1);
    expect(sites).toHaveBeenCalledTimes(1);
  });

  it("asks nothing without game data", async () => {
    await useGameDataStore.getState().unload();
    planetData().request(keys(GLACIER));
    expect(getDepositTypes).not.toHaveBeenCalled();
  });
});
