import { beforeEach, describe, expect, it } from "vitest";

import type { Op } from "../../generated/Op";
import { openFixtureSave, openFixtureScenario } from "../editorFixture";
import { useGalaxyStore } from "../galaxyStore";
import { useMapChromeStore } from "../mapChromeStore";
import { SYSTEMS, editResult } from "../fixture";
import { linkWormholePair, renumberWormholePair, unlinkWormholePair } from "./wormholeEdits";
import { mockedIpc } from "../../test/ipc";
import { said } from "../../test/builders";

/** Puts `pair` on the fixture systems `ids`, as the galaxy the store reads. */
function paired(pair: number | null, ...ids: number[]): void {
  useGalaxyStore.getState().applyDelta({
    systems: ids.map((id) => ({ ...SYSTEMS[id], wormhole_pair: pair })),
  });
}

beforeEach(async () => {
  await openFixtureSave();
});

describe("wormhole pairs", () => {
  beforeEach(async () => {
    await openFixtureScenario();
  });

  it("linkWormholePair numbers the new pair past every pair in use, from 1, and shows the layer", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    useMapChromeStore.setState({
      layers: { ...useMapChromeStore.getState().layers, day_one_bypasses: false },
    });
    await linkWormholePair(0, 3);
    expect(useMapChromeStore.getState().layers.day_one_bypasses).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetWormholePair",
      a: 0,
      b: 3,
      pair: 1,
    });

    paired(4, 1, 2);
    await linkWormholePair(0, 3);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetWormholePair",
      a: 0,
      b: 3,
      pair: 5,
    });
  });

  it("unlinkWormholePair parts two ends of one pair, and refuses systems that share none", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    paired(2, 1, 2);
    expect(await unlinkWormholePair(1, 2)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetWormholePair",
      a: 1,
      b: 2,
      pair: null,
    });

    expect(await unlinkWormholePair(1, 3)).toBe(false);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });
});

describe("a save's wormhole pairs", () => {
  it("linkWormholePair adds a natural wormhole pair and shows the bypasses layer", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    useMapChromeStore.setState({
      layers: { ...useMapChromeStore.getState().layers, bypasses: false },
    });
    expect(await linkWormholePair(0, 3)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ type: "AddWormholePair", a: 0, b: 3 });
    expect(useMapChromeStore.getState().layers.bypasses).toBe(true);
  });

  it("unlinkWormholePair removes the pair the bypass links join, and refuses systems they do not", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    useGalaxyStore.getState().applyDelta({
      systems: [],
      bypasses: [{ type: "wormhole", a: 1, b: 2 }],
    });
    expect(await unlinkWormholePair(2, 1)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "RemoveWormholePair",
      a: 2,
      b: 1,
    });

    expect(await unlinkWormholePair(1, 3)).toBe(false);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("renumberWormholePair applies the batch the shell builds for the pair", async () => {
    const batch: Op = { type: "Batch", description: said("Renumbered"), ops: [] };
    mockedIpc.renumberWormholeOp.mockResolvedValueOnce(batch);
    mockedIpc.applyOp.mockResolvedValue(editResult());
    expect(await renumberWormholePair(1, 140)).toBe(true);
    expect(mockedIpc.renumberWormholeOp).toHaveBeenCalledWith(1, 140);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(batch);
  });
});
