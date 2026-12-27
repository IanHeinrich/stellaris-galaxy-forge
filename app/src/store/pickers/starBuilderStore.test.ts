import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import { ready } from "../../lib/read";
import {
  arrangement,
  placedNode,
  saveBody,
  starClassesOf,
  starType,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { openWith } from "../../test/session";
import { editResult, OPEN_RESULT } from "../fixture";
import { useGameDataStore } from "../gameDataStore";
import { armSession, resetStores } from "../storeFixture";
import { REST_MS } from "./restedRoll";
import { useStarBuilderStore } from "./starBuilderStore";

const PAIR = arrangement("binary_1", 2, "Close pair", 1);
const TRIO = arrangement("trinary_1", 3, "Close trio", 1);
const builder = () => useStarBuilderStore.getState();
/** A system of two stars `apart` from each other. */
const system = (id: number, apart = 100): PlacedSystem => ({
  node: placedNode(id, -50, -20),
  details: systemDetails({
    id,
    planets: [
      saveBody(1, "pc_g_star", [0, 0], 0, 20),
      saveBody(2, "pc_m_star", [apart, 0], apart, 20),
    ],
  }),
  roll: null,
});
const rolled = () => mockedIpc.showNewSystems.mock.calls.map(([seed]) => seed);
const rest = () => vi.advanceTimersByTimeAsync(REST_MS);

beforeEach(async () => {
  resetStores();
  stubPrefs();
  armSession();
  await openWith(OPEN_RESULT);
  useGameDataStore.setState({
    status: "ready",
    ...starClassesOf({ sc_g: ["pc_g_star"], sc_k: ["pc_k_star"], sc_m: ["pc_m_star"] }),
    arrangements: ready([PAIR, TRIO]),
    starTypes: ready(["pc_g_star", "pc_k_star", "pc_m_star"].map((key) => starType(key))),
  });
  mockedIpc.fileStarClass.mockResolvedValue("sc_g");
  mockedIpc.addBuiltSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
  mockedIpc.showNewSystems.mockResolvedValue([system(6)]);
  vi.useFakeTimers();
  builder().openAt({ x: -50, y: -20 });
});

afterEach(() => {
  builder().close();
  vi.useRealTimers();
});

describe("the builder's system", () => {
  it("is rolled once the choices have rested, and placed from the seed it is shown at", async () => {
    builder().setCount(3);
    builder().setStar(0, "pc_m_star");
    builder().setNoPlanets(true);
    expect(mockedIpc.showNewSystems).not.toHaveBeenCalled();
    await rest();
    expect(mockedIpc.showNewSystems.mock.calls).toEqual([
      [
        builder().seed,
        -50,
        -20,
        {
          kind: "system",
          pick: {
            kind: "built",
            layout: "trinary_1",
            stars: ["pc_m_star", "pc_k_star", "pc_m_star"],
            star_class: null,
            planets: false,
          },
        },
        false,
      ],
    ]);
    expect(builder().shown?.system).toEqual(system(6));

    const [seed] = rolled();
    expect(await builder().place()).toBe(true);
    expect(mockedIpc.addBuiltSystem.mock.calls.map(([sent]) => sent)).toEqual([seed]);
    expect(builder().point).toBeNull();
  });

  it("is rolled from a new seed on Shuffle, which Place then sends", async () => {
    await rest();
    builder().shuffle();
    await vi.advanceTimersByTimeAsync(0);
    const [first, second] = rolled();
    expect(second).not.toBe(first);
    await rest();
    expect(rolled()).toHaveLength(2);
    await builder().place();
    expect(mockedIpc.addBuiltSystem.mock.calls[0][0]).toBe(second);
  });

  it("is rolled again while its stars overlap, and placed from the seed that parted them", async () => {
    mockedIpc.showNewSystems
      .mockResolvedValueOnce([system(6, 1)])
      .mockResolvedValueOnce([system(7, 1)])
      .mockResolvedValueOnce([system(8)]);
    await rest();
    expect(new Set(rolled()).size).toBe(3);
    expect(builder().shown?.system).toEqual(system(8));
    await builder().place();
    expect(mockedIpc.addBuiltSystem.mock.calls[0][0]).toBe(rolled()[2]);
  });

  it("is shown with its stars overlapping where no seed parts them", async () => {
    mockedIpc.showNewSystems.mockResolvedValue([system(6, 1)]);
    await rest();
    expect(rolled()).toHaveLength(8);
    expect(builder().shown).toMatchObject({ seed: rolled()[7], system: system(6, 1) });
  });

  it("stays until the next is here, and a roll that answers late is dropped", async () => {
    await rest();
    let answer!: (systems: PlacedSystem[]) => void;
    mockedIpc.showNewSystems.mockReturnValueOnce(new Promise((done) => (answer = done)));
    builder().setCount(3);
    await rest();
    expect(builder().shown?.system.node.id).toBe(6);
    mockedIpc.showNewSystems.mockResolvedValueOnce([system(8)]);
    builder().setCount(2);
    await rest();
    answer([system(7)]);
    await vi.advanceTimersByTimeAsync(0);
    expect(builder().shown?.system.node.id).toBe(8);
  });

  it("is waited for by Place, once, and not placed when a choice changes meanwhile", async () => {
    let answer!: (systems: PlacedSystem[]) => void;
    mockedIpc.showNewSystems.mockReturnValueOnce(new Promise((done) => (answer = done)));
    const changed = builder().place();
    builder().setStarClass("sc_k");
    answer([system(6)]);
    await rest();
    expect(await changed).toBe(false);
    expect(mockedIpc.addBuiltSystem).not.toHaveBeenCalled();

    const [once, again] = [builder().place(), builder().place()];
    await vi.advanceTimersByTimeAsync(0);
    expect([await once, await again]).toEqual([true, false]);
    expect(mockedIpc.addBuiltSystem).toHaveBeenCalledOnce();
  });

  it("gives way to why it can't be made, which blocks Place until a choice changes", async () => {
    mockedIpc.showNewSystems.mockRejectedValueOnce(new Error("no room"));
    await rest();
    expect(builder()).toMatchObject({ shown: null, failed: "no room" });
    expect(await builder().place()).toBe(false);
    builder().setNoPlanets(true);
    expect(builder().failed).toBeNull();
  });

  it("is rolled when the arrangements arrive after the builder opened, and never once it closed", async () => {
    useGameDataStore.setState({ arrangements: ready([TRIO]) });
    await rest();
    expect(rolled()).toHaveLength(1);
    builder().close();
    useGameDataStore.setState({ arrangements: ready([PAIR]) });
    await rest();
    expect(rolled()).toHaveLength(1);
  });
});
