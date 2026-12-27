import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stubPrefs } from "../../test/prefs";
import type { GameDataSummary } from "../../generated/GameDataSummary";
import type { InitializerView } from "../../generated/InitializerView";
import { gameDataSummary, initializerView, SYSTEMS, editResult } from "../fixture";

import * as ipc from "../../api/ipc";
import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import {
  browserEntries,
  browserGroups,
  browserKey,
} from "../../lib/initializer/initializerBrowser";
import { buildIndex } from "../../lib/initializer/initializerSearch";
import { SpatialGrid } from "../../lib/spatialGrid";
import { specialLinksNow } from "../galaxy/specialLinks";
import { useGalaxyStore } from "../galaxyStore";
import { useToolStore } from "../toolStore";
import { useGameDataStore } from "../gameDataStore";
import {
  RANDOM_KEY,
  exampleNow,
  useInitializerBrowserStore,
  visibleEntriesOf,
} from "./initializerBrowserStore";
import { REST_MS } from "./shownSystems";
import { useMapChromeStore } from "../mapChromeStore";
import {
  clusterMember,
  described,
  detail,
  placedNode,
  specialPick,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { ready, WAITING, valueOf } from "../../lib/read";

const mocked = {
  applyOp: vi.mocked(ipc.applyOp),
  getInitializers: vi.mocked(ipc.getInitializers),
};

const INSTALL = "C:/Stellaris";
const VANILLA = INSTALL + "/common/solar_system_initializers";

const entry = (name: string, file: string, rest: Partial<InitializerView> = {}): InitializerView =>
  initializerView({ name, source: VANILLA + "/" + file, ...rest });

const HOME = entry("empire_init_01", "empire_initializers.txt", {
  usage: "empire_init",
  empire_spawn: true,
});
const SOL = entry("sol_system", "sol_initializers.txt", { usage: "misc_system_init" });
const BASIC = entry("basic_init_01", "misc_system_initializers.txt");
const LIST = [HOME, SOL, BASIC];

const SUMMARY: GameDataSummary = gameDataSummary({ install: INSTALL, mods: [] });

const stored = new Map<string, string>();

const browser = () => useInitializerBrowserStore.getState();
const appliedOps = () => mocked.applyOp.mock.calls.map((call) => call[0]);

/** What `useVisibleEntries` derives, from the stores as they stand. */
const visible = () => {
  const { pinned, recent, query, group } = browser();
  const { initializers, names, megastructureTypes } = useGameDataStore.getState();
  const entries = browserEntries(valueOf(initializers) ?? [], [], true);
  const tree = browserGroups(entries, pinned, recent, megastructureTypes);
  return visibleEntriesOf(buildIndex(entries, names), query, group, tree).map(browserKey);
};
const system = (id: number): PlacedSystem => ({
  node: placedNode(id, 10, -4),
  details: systemDetails(),
  roll: null,
});
const askedFor = () => mockedIpc.showNewSystems.mock.calls.map(([, , , placing]) => placing);
const layoutOf = (layout: string) => ({ kind: "system", pick: { kind: "layout", layout } });
const rest = () => vi.advanceTimersByTimeAsync(REST_MS);

beforeEach(() => {
  vi.clearAllMocks();
  stubPrefs(stored);
  mocked.applyOp.mockResolvedValue(editResult());
  mocked.getInitializers.mockResolvedValue(LIST);
  mockedIpc.getSpecialLayouts.mockResolvedValue([]);
  mockedIpc.getSpecialClusters.mockResolvedValue([]);
  mockedIpc.showNewSystems.mockResolvedValue([system(6)]);
  useGameDataStore.setState({
    status: "ready",
    summary: SUMMARY,
    initializers: ready(LIST),
    names: new Map(),
  });
  useGalaxyStore.setState({ galaxy: null, systems: new Map(SYSTEMS.map((s) => [s.id, s])) });
  useMapChromeStore.setState({ highlightInitializer: null });
  useInitializerBrowserStore.setState({
    open: false,
    mode: "assign",
    targets: [],
    pending: null,
    query: "",
    group: null,
    highlighted: null,
    pinned: [],
    recent: [],
    defaultKey: null,
    spawnWeight: null,
  });
});

describe("openFor", () => {
  it("captures the targets it was opened over", () => {
    browser().openFor([1, 4, 5]);
    expect(browser().open).toBe(true);
    expect(browser().targets).toEqual([1, 4, 5]);
  });

  it("does nothing without a target", () => {
    browser().openFor([]);
    expect(browser().open).toBe(false);
    expect(browser().targets).toEqual([]);
  });

  it("reads the initializers when the game data has not, and not when it has", () => {
    useGameDataStore.setState({ initializers: WAITING });
    browser().openFor([1]);
    expect(mocked.getInitializers).toHaveBeenCalledTimes(1);

    useGameDataStore.setState({ initializers: ready(LIST) });
    browser().openFor([1]);
    expect(mocked.getInitializers).toHaveBeenCalledTimes(1);
  });
});

describe("the highlight on open", () => {
  const carrying = (initializers: Record<number, string>) => {
    const systems = new Map(useGalaxyStore.getState().systems);
    for (const [id, initializer] of Object.entries(initializers)) {
      systems.set(Number(id), { ...systems.get(Number(id))!, initializer });
    }
    useGalaxyStore.setState({ systems });
  };

  it("is the initializer every target already carries, its weight and ring with it", () => {
    carrying({ 1: HOME.name, 2: HOME.name });
    browser().openFor([1, 2]);
    expect(browser().highlighted).toBe(HOME.name);
    expect(browser().spawnWeight).toBe(1);
    expect(useMapChromeStore.getState().highlightInitializer).toBe(HOME.name);
  });

  it("is random over targets that carry none", () => {
    carrying({ 2: "" });
    browser().openFor([2]);
    expect(browser().highlighted).toBe(RANDOM_KEY);
  });

  it("is on nothing when the targets differ, or the game data has not got the shared one", async () => {
    useInitializerBrowserStore.setState({ highlighted: BASIC.name });
    carrying({ 1: HOME.name, 2: SOL.name });
    browser().openFor([1, 2]);
    expect(browser().highlighted).toBeNull();
    expect(await browser().assign()).toBe(false);
    expect(appliedOps()).toEqual([]);

    useInitializerBrowserStore.setState({ highlighted: BASIC.name });
    carrying({ 2: "gone_init" });
    browser().openFor([2]);
    expect(browser().highlighted).toBeNull();
  });

  it("is in the list, whatever group and search the window was left on", () => {
    browser().openToCreate(0, 0, "empire");
    browser().setQuery("empire");
    carrying({ 2: SOL.name });
    browser().openFor([2]);
    expect(browser()).toMatchObject({ highlighted: SOL.name, group: null, query: "" });
    expect(visible()).toContain(SOL.name);
  });

  it("is the shared one while the initializers are still being read", () => {
    useGameDataStore.setState({ initializers: WAITING });
    browser().openFor([2]);
    expect(browser().highlighted).toBe(BASIC.name);
  });

  it("is picked again on every open", () => {
    browser().openFor([2]);
    browser().highlight(SOL.name);
    browser().close();
    browser().openFor([2]);
    expect(browser().highlighted).toBe(BASIC.name);
  });
});

describe("highlight", () => {
  it("rings the highlighted key on the map, and the empty key for random", () => {
    browser().highlight(SOL.name);
    expect(useMapChromeStore.getState().highlightInitializer).toBe("sol_system");

    browser().highlight(RANDOM_KEY);
    expect(useMapChromeStore.getState().highlightInitializer).toBe("");

    browser().highlight(null);
    expect(useMapChromeStore.getState().highlightInitializer).toBe(null);
  });

  it("puts the spawn weight back to the entry's default on every change", () => {
    browser().highlight(HOME.name);
    expect(browser().spawnWeight).toBe(1);

    browser().setSpawnWeight(7);
    browser().highlight(HOME.name);
    expect(browser().spawnWeight).toBe(7);

    browser().highlight(SOL.name);
    expect(browser().spawnWeight).toBe(null);
  });
});

describe("close", () => {
  it("clears the map highlight", () => {
    browser().openFor([1]);
    browser().highlight(SOL.name);
    browser().close();
    expect(browser().open).toBe(false);
    expect(useMapChromeStore.getState().highlightInitializer).toBe(null);
  });
});

describe("assign", () => {
  it("sends one SetInitializer for one target, and no weight with it", async () => {
    browser().openFor([2]);
    browser().highlight(HOME.name);
    await browser().assign();
    expect(appliedOps()).toEqual([
      { type: "SetInitializer", system: 2, initializer: "empire_init_01" },
    ]);

    browser().openFor([2]);
    browser().highlight(SOL.name);
    await browser().assign();
    expect(appliedOps()[1]).toEqual({
      type: "SetInitializer",
      system: 2,
      initializer: "sol_system",
    });
  });

  it("writes no initializer for random", async () => {
    browser().openFor([2]);
    browser().highlight(RANDOM_KEY);
    await browser().assign();
    expect(appliedOps()).toEqual([{ type: "SetInitializer", system: 2, initializer: null }]);
    expect(browser().recent).toEqual([]);
  });

  it("sends one Batch of SetInitializer for several targets", async () => {
    browser().openFor([0, 2, 3]);
    browser().highlight(SOL.name);
    await browser().assign();
    expect(appliedOps()).toEqual([
      {
        type: "Batch",
        description: described("Set the initializer of 3 systems"),
        ops: [
          { type: "SetInitializer", system: 0, initializer: "sol_system" },
          { type: "SetInitializer", system: 2, initializer: "sol_system" },
          { type: "SetInitializer", system: 3, initializer: "sol_system" },
        ],
      },
    ]);
  });

  it("makes no edit of what the systems already have, and closes all the same", async () => {
    const before = useGalaxyStore.getState().systems.get(2)!.initializer;
    expect(before).toBe(BASIC.name);
    browser().openFor([2]);
    expect(await browser().assign()).toBe(true);
    expect(browser().open).toBe(false);

    const systems = new Map(useGalaxyStore.getState().systems);
    for (const id of [0, 3]) systems.set(id, { ...systems.get(id)!, initializer: "" });
    useGalaxyStore.setState({ systems });
    browser().openFor([0, 3]);
    browser().highlight(RANDOM_KEY);
    expect(await browser().assign()).toBe(true);
    expect(appliedOps()).toEqual([]);

    browser().openFor([0, 2, 3]);
    browser().highlight(BASIC.name);
    await browser().assign();
    browser().openFor([0, 2]);
    browser().highlight(BASIC.name);
    await browser().assign();
    expect(appliedOps()).toEqual([
      {
        type: "Batch",
        description: described("Set the initializer of 2 systems"),
        ops: [
          { type: "SetInitializer", system: 0, initializer: "basic_init_01" },
          { type: "SetInitializer", system: 3, initializer: "basic_init_01" },
        ],
      },
      { type: "SetInitializer", system: 0, initializer: "basic_init_01" },
    ]);
  });

  it("closes unless it is asked to stay open", async () => {
    browser().openFor([2]);
    browser().highlight(SOL.name);
    await browser().assign(true);
    expect(browser().open).toBe(true);
    await browser().assign();
    expect(browser().open).toBe(false);
  });

  it("notes the key as recent, newest first, deduped and capped, and persists it", async () => {
    browser().openFor([2]);
    for (let i = 0; i < 11; i++) {
      browser().highlight("init_" + i);
      await browser().assign(true);
    }
    browser().highlight("init_5");
    await browser().assign(true);

    const recent = browser().recent;
    expect(recent).toHaveLength(10);
    expect(recent[0]).toBe("init_5");
    expect(recent.filter((key) => key === "init_5")).toHaveLength(1);
    expect(recent).not.toContain("init_0");
    expect(JSON.parse(stored.get("sgf.initializers.recent") ?? "[]")).toEqual(recent);
  });

  it("does nothing without a target or a highlighted choice", async () => {
    browser().highlight(SOL.name);
    expect(await browser().assign()).toBe(false);

    useInitializerBrowserStore.setState({ targets: [2], highlighted: null });
    expect(await browser().assign()).toBe(false);
    expect(mocked.applyOp).not.toHaveBeenCalled();
  });
});

describe("setDefault", () => {
  it("remembers the machine's default and clears it back to random", () => {
    browser().setDefault(SOL.name);
    expect(browser().defaultKey).toBe("sol_system");
    expect(JSON.parse(stored.get("sgf.initializers.default") ?? "null")).toBe("sol_system");

    browser().setDefault(null);
    expect(browser().defaultKey).toBe(null);
    expect(JSON.parse(stored.get("sgf.initializers.default") ?? '"kept"')).toBe(null);
  });
});

describe("create mode", () => {
  it("opens over a world point with no targets", () => {
    browser().openToCreate(-120.5, 45);
    expect(browser().open).toBe(true);
    expect(browser().mode).toBe("create");
    expect(browser().pending).toEqual({ x: -120.5, y: 45 });
    expect(browser().targets).toEqual([]);
  });

  it("sends one AddSystem for the highlighted entry, notes it and closes", async () => {
    browser().openToCreate(10, -4);
    browser().highlight(HOME.name);

    expect(await browser().assign()).toBe(true);
    expect(appliedOps()).toEqual([
      {
        type: "AddSystem",
        system: null,
        x: 10,
        y: -4,
        name: null,
        initializer: "empire_init_01",
        spawn_weight: 1,
        spawn_script: null,
      },
    ]);
    expect(browser().recent).toEqual(["empire_init_01"]);
    expect(browser().open).toBe(false);
  });

  it("creates a system with no initializer and no weight for random", async () => {
    browser().openToCreate(1, 2);
    browser().highlight(RANDOM_KEY);
    await browser().assign();
    expect(appliedOps()).toEqual([
      {
        type: "AddSystem",
        system: null,
        x: 1,
        y: 2,
        name: null,
        initializer: null,
        spawn_weight: null,
        spawn_script: null,
      },
    ]);
    expect(browser().recent).toEqual([]);
  });

  it("adds one system and closes, asked to stay open or not", async () => {
    browser().openToCreate(1, 2);
    browser().highlight(SOL.name);
    const both = [browser().assign(true), browser().assign(true)];
    expect(await Promise.all(both)).toEqual([true, false]);
    expect(browser().open).toBe(false);
    expect(mocked.applyOp).toHaveBeenCalledTimes(1);
  });
});

describe("a new system joined to the ones near it", () => {
  const links = () =>
    specialLinksNow({ places: [{ x: 10, y: -4, star_class: null, refused: null }], lanes: [] });

  beforeEach(() => {
    const { systems } = useGalaxyStore.getState();
    const grid = new SpatialGrid();
    grid.build(systems.values());
    useGalaxyStore.setState({ grid });
    browser().openToCreate(10, -4);
    browser().highlight(HOME.name);
  });

  it("keeps its weight, and its lanes are the ones the map shows", async () => {
    browser().setJoin(true);
    browser().setSpawnWeight(3);
    const near = links().map(([, id]) => id);
    expect(near.length).toBeGreaterThan(0);
    const first = Math.max(...useGalaxyStore.getState().systems.keys()) + 1;
    await browser().assign();

    const [op] = appliedOps();
    if (op.type !== "Batch") throw new Error(op.type);
    expect(op.ops).toEqual([
      {
        type: "AddSystems",
        systems: [
          {
            system: first,
            x: 10,
            y: -4,
            name: null,
            initializer: HOME.name,
            spawn_weight: 3,
            spawn_script: null,
          },
        ],
      },
      { type: "AddLanePairs", lanes: near.map((b) => ({ a: first, b, bridge: false })) },
    ]);
    expect(stored.get("sgf.special.join")).toBe("true");
  });

  it("lays lanes from every copy symmetry adds", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 2 } });
    browser().setJoin(true);
    await browser().assign();
    useToolStore.setState({ symmetry: { kind: "off" } });

    const [op] = appliedOps();
    if (op.type !== "Batch") throw new Error(op.type);
    const [systems, lanes] = op.ops;
    if (systems.type !== "AddSystems" || lanes.type !== "AddLanePairs") throw new Error("ops");
    expect(systems.systems.map(({ x, y }) => [x, y])).toEqual([
      [10, -4],
      [-10, 4],
    ]);
    const ends = new Set(lanes.lanes.map(({ a }) => a));
    expect([...ends].sort()).toEqual(systems.systems.map((s) => s.system));
  });
});

describe("the example", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it("is asked for once, when an arrow held down the whole list has rested", async () => {
    browser().openToCreate(10, -4);
    for (let i = 0; i < 848; i++) {
      browser().highlight(`init_${i}`);
      await vi.advanceTimersByTimeAsync(30);
    }
    expect(askedFor()).toEqual([]);
    await rest();
    expect(askedFor()).toEqual([layoutOf("init_847")]);
    expect(exampleNow(browser())).toMatchObject({ key: "init_847", systems: [system(6)] });
  });

  it("is of the system changed, where that stands, and of any system for Random", async () => {
    const { x, y } = useGalaxyStore.getState().systems.get(2)!;
    browser().openFor([2]);
    await rest();
    browser().highlight(RANDOM_KEY);
    await rest();
    expect(mockedIpc.showNewSystems.mock.calls.map((call) => call.slice(1, 4))).toEqual([
      [x, y, layoutOf(BASIC.name)],
      [x, y, { kind: "system", pick: { kind: "random" } }],
    ]);
  });

  it("is another one on Shuffle, and never holds up the choice", async () => {
    browser().openToCreate(10, -4);
    browser().highlight(SOL.name);
    await rest();
    mockedIpc.showNewSystems.mockReturnValue(new Promise(() => undefined));
    browser().shuffle();
    const [first, second] = mockedIpc.showNewSystems.mock.calls.map(([seed]) => seed);
    expect(second).not.toBe(first);
    expect(exampleNow(browser())).toBeNull();
    expect(await browser().assign()).toBe(true);
  });

  it("says why there is none, and is not asked for once the window has closed", async () => {
    browser().openToCreate(10, -4);
    mockedIpc.showNewSystems.mockRejectedValueOnce(new Error("no such class"));
    browser().highlight(SOL.name);
    await rest();
    expect(browser()).toMatchObject({ shown: null, failed: "no such class" });
    browser().highlight(HOME.name);
    browser().close();
    await rest();
    expect(askedFor()).toEqual([layoutOf(SOL.name)]);
  });
});

describe("a cluster", () => {
  const ROLL: ClusterRoll = {
    members: [
      clusterMember("Home", { x: 10, y: -4, star_class: "sc_g" }),
      clusterMember("Core", { x: 40, y: 10 }),
    ],
    lanes: [[0, 1]],
  };

  beforeEach(() => {
    mockedIpc.rollSpecialCluster.mockResolvedValue(ROLL);
    mockedIpc.addSpecialCluster.mockResolvedValue(editResult({ delta: { systems: [] } }));
    browser().openToCreate(10, -4);
    browser().highlight("cluster:ratlings");
  });

  it("is placed as it is shown, once it is", async () => {
    expect(await browser().assign()).toBe(true);
    const [seed] = mockedIpc.rollSpecialCluster.mock.calls[0];
    expect(mockedIpc.addSpecialCluster.mock.calls).toEqual([[seed, 10, -4, "ratlings", true, []]]);
    expect(browser().recent).toEqual(["cluster:ratlings"]);
    expect(browser().open).toBe(false);
  });

  it("is not placed where one of its systems can't stand", async () => {
    const members = ROLL.members.map((m, i) => (i === 1 ? { ...m, refused: detail("taken") } : m));
    mockedIpc.rollSpecialCluster.mockResolvedValue({ ...ROLL, members });
    expect(await browser().assign()).toBe(false);
    expect(mockedIpc.addSpecialCluster).not.toHaveBeenCalled();
    expect(browser().open).toBe(true);
  });

  it("goes in once and closes the window, asked to stay open or not", async () => {
    await until(() => expect(exampleNow(browser())).not.toBeNull());
    expect(await browser().assign(true)).toBe(true);
    expect(browser().open).toBe(false);
    expect(mockedIpc.addSpecialCluster).toHaveBeenCalledTimes(1);
  });
});

it("places the row moved on to while a cluster's roll was on its way, and not the cluster", async () => {
  mockedIpc.rollSpecialCluster.mockReturnValue(new Promise(() => undefined));
  browser().openToCreate(1, 2);
  browser().highlight("cluster:ratlings");
  void browser().assign();
  browser().highlight(SOL.name);
  expect(await browser().assign()).toBe(true);
  expect(appliedOps()).toMatchObject([{ type: "AddSystem", initializer: SOL.name }]);
  expect(mockedIpc.addSpecialCluster).not.toHaveBeenCalled();
});

describe("an answer still being written", () => {
  /** The next edit's answer, held until it is let go. */
  function held() {
    let land!: () => void;
    mocked.applyOp.mockReturnValueOnce(
      new Promise((done) => (land = () => done(editResult({ delta: { systems: [] } })))),
    );
    return () => land();
  }
  const placed = () =>
    appliedOps().map((op) => op.type === "AddSystem" && [op.x, op.y, op.initializer]);

  it("doesn't close the window opened since", async () => {
    const land = held();
    browser().openToCreate(1, 2);
    browser().highlight(SOL.name);
    const first = browser().assign();
    browser().close();
    browser().openToCreate(3, 4);
    browser().highlight(BASIC.name);
    land();
    expect(await first).toBe(true);
    expect(browser()).toMatchObject({ open: true, pending: { x: 3, y: 4 } });
    expect(await browser().assign()).toBe(true);
    expect(placed()).toEqual([
      [1, 2, SOL.name],
      [3, 4, BASIC.name],
    ]);
  });

  it("is followed by the next choice of a window kept open", async () => {
    const land = held();
    browser().openFor([2]);
    browser().highlight(SOL.name);
    const first = browser().assign(true);
    browser().highlight(HOME.name);
    const second = browser().assign();
    land();
    expect(await Promise.all([first, second])).toEqual([true, true]);
    expect(appliedOps()).toEqual([
      { type: "SetInitializer", system: 2, initializer: SOL.name },
      { type: "SetInitializer", system: 2, initializer: HOME.name },
    ]);
    expect(browser().open).toBe(false);
  });

  it("is written once however often it is pressed, where it closes the window", async () => {
    const land = held();
    browser().openToCreate(1, 2);
    browser().highlight(SOL.name);
    const first = browser().assign();
    expect(await browser().assign()).toBe(false);
    land();
    expect(await first).toBe(true);
    expect(placed()).toEqual([[1, 2, SOL.name]]);
  });
});

it("reads the special systems again once a system is changed and the window stays", async () => {
  browser().openFor([2]);
  await until(() => expect(browser().special.kind).toBe("ready"));
  const layout = specialPick("metal", "Metal Planet");
  mockedIpc.getSpecialLayouts.mockResolvedValue([layout]);
  browser().highlight(SOL.name);
  await browser().assign(true);
  await until(() => expect(browser().special).toEqual(ready([{ kind: "layout", pick: layout }])));
});

it("opens at the group it was left on, and at the special systems when asked", () => {
  browser().openToCreate(0, 0);
  browser().setGroup("mods");
  browser().openToCreate(0, 0, "special");
  expect(browser().group).toBe("special");
  browser().openToCreate(0, 0);
  expect(browser().group).toBe("mods");
  browser().setGroup(null);
});

describe("togglePin", () => {
  it("pins, unpins and persists", () => {
    browser().togglePin(SOL.name);
    expect(browser().pinned).toEqual(["sol_system"]);
    expect(JSON.parse(stored.get("sgf.initializers.pinned") ?? "[]")).toEqual(["sol_system"]);

    browser().togglePin(SOL.name);
    expect(browser().pinned).toEqual([]);
    expect(JSON.parse(stored.get("sgf.initializers.pinned") ?? "[]")).toEqual([]);
  });
});

describe("the visible entries", () => {
  it("is every entry the query matches, narrowed to the selected group", () => {
    expect(visible()).toEqual([BASIC.name, HOME.name, SOL.name]);

    browser().setGroup("empire");
    expect(visible()).toEqual([HOME.name]);

    browser().setQuery("sol");
    expect(visible()).toEqual([]);

    browser().setGroup(null);
    expect(visible()).toEqual([SOL.name]);
  });
});

describe("the pins and recent picks", () => {
  it("are read back under the keys they were saved to", async () => {
    stored.set("sgf.initializers.pinned", JSON.stringify(["sol_system", "basic_init_01"]));
    stored.set("sgf.initializers.recent", JSON.stringify(["empire_init_01"]));
    stored.set("sgf.initializers.default", JSON.stringify("sol_system"));
    vi.resetModules();

    const fresh = (await import("./initializerBrowserStore")).useInitializerBrowserStore.getState();
    expect(fresh.pinned).toEqual(["sol_system", "basic_init_01"]);
    expect(fresh.recent).toEqual(["empire_init_01"]);
    expect(fresh.defaultKey).toBe("sol_system");
  });

  it("start empty when nothing was saved, or what was is not a list of keys", async () => {
    stored.set("sgf.initializers.pinned", JSON.stringify([1, 2]));
    vi.resetModules();

    const fresh = (await import("./initializerBrowserStore")).useInitializerBrowserStore.getState();
    expect(fresh.pinned).toEqual([]);
    expect(fresh.recent).toEqual([]);
    expect(fresh.defaultKey).toBe(null);
  });
});
