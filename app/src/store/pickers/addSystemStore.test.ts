import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EditResult } from "../../generated/EditResult";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import { STARS_GROUP } from "../../lib/addSystemRows";
import { placedNode, systemDetails } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { openWith } from "../../test/session";
import { later } from "../../test/wait";
import { editResult, OPEN_RESULT } from "../fixture";
import { useGameDataStore } from "../gameDataStore";
import { armSession, resetStores } from "../storeFixture";
import { useAddSystemStore } from "./addSystemStore";
import { REST_MS } from "./restedRoll";
import { useInitializerBrowserStore } from "./initializerBrowserStore";

const window = () => useAddSystemStore.getState();
const system = (id: number): PlacedSystem => ({
  node: placedNode(id, -50, -20),
  details: systemDetails(),
  roll: null,
});
const askedFor = () => mockedIpc.showNewSystems.mock.calls.map(([, , , placing]) => placing);
const rest = () => vi.advanceTimersByTimeAsync(REST_MS);

beforeEach(async () => {
  resetStores();
  stubPrefs();
  armSession();
  await openWith(OPEN_RESULT);
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.getSpecialLayouts.mockResolvedValue([]);
  mockedIpc.getSpecialClusters.mockResolvedValue([]);
  mockedIpc.showNewSystems.mockResolvedValue([system(6)]);
  vi.useFakeTimers();
  window().openAt({ x: -50, y: -20 });
});

afterEach(() => {
  vi.useRealTimers();
});

describe("the Add a system window's picture", () => {
  it("is asked for only once the choice has rested, however long the list is run through", async () => {
    for (let i = 0; i < 300; i++) {
      window().highlight(`star:sc_${i}`);
      await vi.advanceTimersByTimeAsync(30);
    }
    expect(mockedIpc.showNewSystems).not.toHaveBeenCalled();
    await rest();
    expect(askedFor()).toEqual([{ kind: "system", pick: { kind: "class", star_class: "sc_299" } }]);
    expect(window().shown).toEqual({
      key: "star:sc_299",
      seed: window().seed,
      extras: true,
      gameData: "ready/0",
      cluster: null,
      systems: [system(6)],
    });
  });

  it("keeps the last one until the next is here, and drops one that answers late", async () => {
    window().highlight("star:sc_g");
    await rest();
    let answer!: (systems: PlacedSystem[]) => void;
    mockedIpc.showNewSystems.mockReturnValueOnce(new Promise((done) => (answer = done)));
    window().highlight("star:sc_m");
    await rest();
    expect(window().shown?.key).toBe("star:sc_g");

    mockedIpc.showNewSystems.mockResolvedValueOnce([system(8)]);
    window().highlight("star:sc_k");
    await rest();
    answer([system(7)]);
    await vi.advanceTimersByTimeAsync(0);
    expect(window().shown).toEqual({
      key: "star:sc_k",
      seed: window().seed,
      extras: true,
      gameData: "ready/0",
      cluster: null,
      systems: [system(8)],
    });
  });

  it("is of the seed that Place sends, and Shuffle rolls another", async () => {
    mockedIpc.addRandomSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
    window().highlight("star:sc_g");
    await rest();
    window().shuffle();
    await vi.advanceTimersByTimeAsync(0);
    const [first, second] = mockedIpc.showNewSystems.mock.calls.map(([seed]) => seed);
    expect(second).not.toBe(first);

    expect(await window().place()).toBe(true);
    expect(mockedIpc.addRandomSystem.mock.calls).toEqual([
      [second, -50, -20, { kind: "class", star_class: "sc_g" }, []],
    ]);
    expect(window().point).toBeNull();
    expect(window().recent).toEqual(["star:sc_g"]);
  });

  it("gives way to why its system can't be rolled", async () => {
    window().highlight("star:sc_g");
    await rest();
    mockedIpc.showNewSystems.mockRejectedValueOnce(new Error("no room"));
    window().highlight("odd_layout");
    await rest();
    expect(window()).toMatchObject({ shown: null, failed: "no room" });
    window().highlight("star:sc_g");
    expect(window().failed).toBeNull();
  });

  it("is not asked for once the window has closed", async () => {
    window().highlight("star:sc_g");
    window().close();
    await rest();
    expect(mockedIpc.showNewSystems).not.toHaveBeenCalled();
  });
});

it("opens the window at the group it was left on, All too", () => {
  for (const group of [STARS_GROUP, null]) {
    window().setGroup(group);
    window().close();
    window().openAt({ x: 0, y: 0 });
    expect(window().group).toBe(group);
  }
});

it("opens with the join last chosen, in the initializer browser too", () => {
  useInitializerBrowserStore.getState().setJoin(true);
  window().openAt({ x: 0, y: 0 });
  expect(window().join).toBe(true);
  window().setJoin(false);
  useInitializerBrowserStore.getState().openToCreate(0, 0);
  expect(useInitializerBrowserStore.getState().join).toBe(false);
});

it("adds another system once, chosen while the one before it is still being added", async () => {
  const first = later<EditResult>();
  const second = later<EditResult>();
  mockedIpc.addRandomSystem
    .mockReset()
    .mockReturnValueOnce(first.promise)
    .mockReturnValueOnce(second.promise);
  window().highlight("star:sc_m");
  const one = window().place();
  await vi.advanceTimersByTimeAsync(0);
  window().close();
  window().openAt({ x: -50, y: -40 });
  window().highlight("star:sc_g");
  const two = window().place();
  await vi.advanceTimersByTimeAsync(0);
  first.land(editResult());
  expect(await one).toBe(true);
  expect(await window().place(), "a second press while it is added").toBe(false);
  second.land(editResult());
  expect(await two).toBe(true);
  expect(mockedIpc.addRandomSystem).toHaveBeenCalledTimes(2);
  expect(window().point).toBeNull();
});
