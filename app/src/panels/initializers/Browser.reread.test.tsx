import type { ReactElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined, useFirstMakeable: () => 0 }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
}));

import { editResult, initializerView, initPlanetView, SYSTEMS } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import {
  RANDOM_KEY,
  useInitializerBrowserStore,
} from "../../store/pickers/initializerBrowserStore";
import { drawnBrowseKeys, drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { until } from "../../test/wait";
import { ready, WAITING } from "../../lib/read";
import { ListBox } from "../browseDialog/ListBox";
import { InitializerBrowser } from "./Browser";

const HOME = initializerView({ name: "empire_init_01" });
const SOL = initializerView({
  name: "sol_system",
  class: "sc_g",
  planets: [
    initPlanetView({ name: "NAME_Sol", class: "star" }),
    initPlanetView({ class: "pc_arid" }),
  ],
});
const LIST = [HOME, SOL];

const browser = () => useInitializerBrowserStore.getState();

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

/** The open browser, its own effects, the dialog's and its frame's run after each render. */
function opened() {
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(run(run(<InitializerBrowser />))));
      return "";
    }),
  );
  const draw = () => {
    host.render();
    // A row highlighted by an effect is drawn by the render after it.
    host.render();
  };
  draw();
  return { draw };
}

/** The row the list shows as highlighted, and whether its button can be pressed. */
function choice(): { row: unknown; use: boolean } {
  const { highlighted } = lastDrawn(({ type }) => type === ListBox, "the list");
  return { row: highlighted, use: drawnButton("Use this system").disabled !== true };
}

/** The initializer the op sent writes. */
async function sentInitializer(): Promise<string | null> {
  await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledOnce());
  const [op] = mockedIpc.applyOp.mock.calls[0];
  if (op.type !== "SetInitializer") throw new Error(op.type);
  return op.initializer;
}

function press(key: string): void {
  drawnBrowseKeys()({ key, target: {}, preventDefault: () => undefined });
}

beforeEach(async () => {
  vi.clearAllMocks();
  stubPrefs();
  vi.stubGlobal("HTMLElement", class {});
  mockedIpc.applyOp.mockResolvedValue(editResult());
  mockedIpc.getSpecialLayouts.mockResolvedValue([]);
  mockedIpc.getSpecialClusters.mockResolvedValue([]);
  mockedIpc.showNewSystems.mockResolvedValue([]);
  useGameDataStore.setState({ status: "ready", initializers: ready(LIST), names: new Map() });
  const systems = new Map(SYSTEMS.map((s) => [s.id, s]));
  systems.set(2, { ...systems.get(2)!, initializer: SOL.name });
  useGalaxyStore.setState({ galaxy: null, systems });
  useInitializerBrowserStore.setState({ query: "", group: null, highlighted: null });
  browser().openFor([2]);
  await until(() => expect(browser().special.kind).toBe("ready"));
});

describe("the initializers read again with the browser open", () => {
  it("leave the highlight where it is, with its button off until they are here", () => {
    const { draw } = opened();
    expect(choice()).toEqual({ row: SOL.name, use: true });

    useGameDataStore.setState({ status: "loading", initializers: WAITING });
    draw();
    expect(browser().highlighted).toBe(SOL.name);
    expect(drawnButton("Use this system").disabled).toBe(true);
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    useGameDataStore.setState({ status: "ready", initializers: ready([...LIST]) });
    draw();
    expect(choice()).toEqual({ row: SOL.name, use: true });
  });

  it("highlight nothing once the row is gone, until the player picks one", () => {
    const { draw } = opened();
    useGameDataStore.setState({ initializers: WAITING });
    draw();
    useGameDataStore.setState({ initializers: ready([HOME]) });
    draw();
    draw();
    expect(choice()).toEqual({ row: null, use: false });
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    press("ArrowDown");
    draw();
    expect(choice()).toEqual({ row: RANDOM_KEY, use: true });
  });

  it("highlight nothing where the search no longer finds the row by its name", () => {
    useGameDataStore.setState({ names: new Map([["NAME_Sol", "Home of man"]]) });
    browser().setQuery("home of man");
    const { draw } = opened();
    expect(choice()).toEqual({ row: SOL.name, use: true });

    useGameDataStore.setState({ names: new Map([["NAME_Sol", "Heimat"]]) });
    draw();
    expect(choice()).toEqual({ row: null, use: false });
  });
});

it("asks for the names of every row in one read as it opens", () => {
  opened();
  expect(mockedIpc.getNames.mock.calls).toEqual([[["sc_g", "NAME_Sol", "pc_arid"]]]);
});

it("opens on no row over systems that differ, until the player picks or searches", async () => {
  browser().openFor([1, 2]);
  await until(() => expect(browser().special.kind).toBe("ready"));
  const { draw } = opened();
  expect(choice()).toEqual({ row: null, use: false });
  press("Enter");
  expect(mockedIpc.applyOp).not.toHaveBeenCalled();

  browser().setQuery("sol");
  draw();
  expect(choice()).toEqual({ row: SOL.name, use: true });
});

it("opens on no row over a system whose initializer turns out to be missing once they are read", async () => {
  browser().close();
  const systems = new Map(useGalaxyStore.getState().systems);
  systems.set(2, { ...systems.get(2)!, initializer: "gone_init" });
  useGalaxyStore.setState({ systems });
  useGameDataStore.setState({ initializers: WAITING });
  browser().openFor([2]);
  await until(() => expect(browser().special.kind).toBe("ready"));
  const { draw } = opened();
  useGameDataStore.setState({ initializers: ready([...LIST]) });
  draw();
  draw();
  expect(choice()).toEqual({ row: null, use: false });
  press("Enter");
  expect(mockedIpc.applyOp).not.toHaveBeenCalled();
});

describe("the highlight once the search is cleared", () => {
  const searchAndClear = (draw: () => void, then?: () => void) => {
    browser().setQuery("empire_init");
    draw();
    expect(choice()).toEqual({ row: HOME.name, use: true });
    then?.();
    draw();
    browser().setQuery("");
    draw();
  };

  it("is on nothing over systems that differ, unless the player lit a row", async () => {
    browser().openFor([1, 2]);
    await until(() => expect(browser().special.kind).toBe("ready"));
    const { draw } = opened();
    searchAndClear(draw);
    expect(choice()).toEqual({ row: null, use: false });
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    const list = () => lastDrawn(({ type }) => type === ListBox, "the list") as unknown;
    searchAndClear(draw, () =>
      (list() as { onHighlight: (key: string) => void }).onHighlight(HOME.name),
    );
    expect(choice()).toEqual({ row: HOME.name, use: true });
  });

  it("is on the initializer in use where the systems share one", () => {
    const { draw } = opened();
    expect(choice()).toEqual({ row: SOL.name, use: true });
    searchAndClear(draw);
    expect(choice()).toEqual({ row: SOL.name, use: true });
  });
});

describe("the highlight as the player searches", () => {
  it("goes to the first initializer found when the search leaves its row out", async () => {
    const { draw } = opened();
    browser().setQuery("empire_init");
    draw();
    expect(choice()).toEqual({ row: HOME.name, use: true });
    press("Enter");
    expect(await sentInitializer()).toBe(HOME.name);
  });

  it("leaves Random for the first initializer found, or for nothing", () => {
    browser().highlight(RANDOM_KEY);
    const { draw } = opened();
    expect(choice()).toEqual({ row: RANDOM_KEY, use: true });
    browser().setQuery("sol");
    draw();
    expect(choice()).toEqual({ row: SOL.name, use: true });

    browser().highlight(RANDOM_KEY);
    browser().setQuery("no such name");
    draw();
    expect(choice()).toEqual({ row: null, use: false });
    expect(lastDrawn(({ type }) => type === ListBox, "the list").keys).toEqual([]);
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("goes to an initializer before Random where both are found", () => {
    const random = initializerView({ name: "sys_random" });
    useGameDataStore.setState({ initializers: ready([random]) });
    browser().highlight(RANDOM_KEY);
    const { draw } = opened();
    browser().setQuery("random");
    draw();
    expect(choice()).toEqual({ row: "sys_random", use: true });
  });

  it("goes to Random only for its own name", () => {
    const { draw } = opened();
    browser().setQuery(" Rand");
    draw();
    expect(choice()).toEqual({ row: RANDOM_KEY, use: true });
  });

  it("lists a highlighted row the first few hundred leave out", async () => {
    const many = Array.from({ length: 400 }, (_, i) =>
      initializerView({ name: `sys_${String(i).padStart(3, "0")}` }),
    );
    useGameDataStore.setState({ initializers: ready(many) });
    browser().highlight("sys_350");
    const { draw } = opened();
    browser().setQuery("sys");
    draw();
    const { keys, more } = lastDrawn(({ type }) => type === ListBox, "the list");
    expect((keys as string[]).slice(-2)).toEqual(["sys_298", "sys_350"]);
    expect(more).toBe(100);
    expect(choice()).toEqual({ row: "sys_350", use: true });
    press("Enter");
    expect(await sentInitializer()).toBe("sys_350");
  });
});
