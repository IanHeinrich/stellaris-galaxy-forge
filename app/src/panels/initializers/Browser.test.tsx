import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { InitializerView } from "../../generated/InitializerView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { SpecialPick } from "../../generated/SpecialPick";
import { editResult, gameDataSummary, initializerView, SYSTEMS } from "../../store/fixture";

// The star icons come from the map's texture cache, which no test renderer can fill.
vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined, useFirstMakeable: () => 0 }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useInspectorStore } from "../../store/inspectorStore";
import {
  RANDOM_KEY,
  useInitializerBrowserStore,
} from "../../store/pickers/initializerBrowserStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { drawnBrowseKeys, drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import {
  clusterPick,
  detail as msgOf,
  initPlanetView,
  name as nameOf,
  placedNode,
  planetSummary,
  specialPick,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { until } from "../../test/wait";
import { NumberField } from "../chrome/tools/NumberField";
import { typedInto, type NumberRange } from "../chrome/tools/typedInto";
import { InitializerBrowser } from "./Browser";
import { ready, WAITING } from "../../lib/read";

const VANILLA = "C:/Stellaris/common/solar_system_initializers/";

const entry = (name: string, rest: Partial<InitializerView> = {}): InitializerView =>
  initializerView({ name, source: VANILLA + "misc_system_initializers.txt", ...rest });

const HOME = entry("empire_init_01", { usage: "empire_init", empire_spawn: true });
const SOL = entry("sol_system", { usage: "misc_system_init" });
const BASIC = entry("basic_init_01");
const VARIED = entry("varied_init", { varies: true, planet_span: { min: 2, max: 5 }, belts: 1 });
const MANY = Array.from({ length: 14 }, (_, i) => entry(`zz_init_${String(i).padStart(2, "0")}`));
const LIST = [HOME, SOL, BASIC, VARIED, ...MANY.slice(1)];

const browser = () => useInitializerBrowserStore.getState();

const read = () => until(() => expect(browser().special.kind).toBe("ready"));
async function openFor(targets: number[]) {
  browser().openFor(targets);
  await read();
}
async function openToCreate(x: number, y: number) {
  browser().openToCreate(x, y);
  await read();
}

const render = () => drawnBy(() => renderToStaticMarkup(<InitializerBrowser />));

/** The row keys the list drew, in order. */
const rowKeys = (html: string) => [...html.matchAll(/id="ib-row-([^"]+)"/g)].map((m) => m[1]);

type KeyHandler = (e: unknown) => void;

/** Presses `key` in the dialog as the browser stands now, the event aimed at `target`. */
function press(
  key: string,
  { shift = false, ctrl = false, meta = false, target = {} as unknown } = {},
): { preventDefault: ReturnType<typeof vi.fn> } {
  render();
  const onKeyDown = drawnBrowseKeys();
  const event = {
    key,
    shiftKey: shift,
    ctrlKey: ctrl,
    metaKey: meta,
    target,
    preventDefault: vi.fn(),
  };
  onKeyDown(event);
  return event;
}

beforeEach(() => {
  vi.clearAllMocks();
  stubPrefs();
  vi.stubGlobal("HTMLElement", class {});
  vi.stubGlobal("document", { activeElement: null });
  mockedIpc.applyOp.mockResolvedValue(editResult());
  mockedIpc.getSpecialLayouts.mockResolvedValue([]);
  mockedIpc.getSpecialClusters.mockResolvedValue([]);
  mockedIpc.showNewSystems.mockResolvedValue([]);
  useGameDataStore.setState({
    status: "ready",
    summary: gameDataSummary({ install: "C:/Stellaris", mods: [] }),
    initializers: ready(LIST),
    names: new Map(),
    starClasses: new Map(),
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

describe("the dialog", () => {
  it("offers a spawn weight only where it is written: a new system of a plain scenario", async () => {
    const WEIGHT = 'aria-label="Spawn weight"';
    const shownFor = async (paint: boolean, open: () => Promise<void>) => {
      useFileSessionStore.setState({
        kind: "scenario",
        capabilities: SCENARIO_CAPABILITIES,
        painted: paint,
      });
      await open();
      browser().highlight(HOME.name);
      return render().includes(WEIGHT);
    };
    expect(await shownFor(false, () => openToCreate(0, 0))).toBe(true);
    const field = lastDrawn(({ type }) => type === NumberField, "the weight") as {
      range: NumberRange;
    };
    expect(typedInto("0", field.range)).toEqual({ kind: "refused" });
    expect(typedInto("0.5", field.range)).toEqual({ kind: "taken", value: 0.5 });
    expect(shown(render())).toContain("Spawn weight");
    expect(shown(render())).not.toContain("spawn_weight");
    expect(await shownFor(true, () => openToCreate(0, 0))).toBe(false);
    expect(await shownFor(false, () => openFor([0]))).toBe(false);
  });

  it("draws nothing while closed", () => {
    expect(render()).toBe("");
  });

  it("holds the search, the groups, the list, the detail and the foot", async () => {
    await openFor([0, 2, 3]);
    const html = render();

    expect(html).toContain('role="dialog"');
    expect(html).toContain('aria-label="Change 3 systems"');
    expect(html).toContain('type="search"');
    expect(html).toContain('placeholder="Search name, planet, script name or file"');
    expect(html).toContain('aria-label="Help: What you can search for"');
    expect(html).toContain('aria-label="Groups of systems"');
    expect(shown(html)).toContain("All 17");
    expect(html).toContain('role="listbox" aria-label="Systems"');
    expect(html.indexOf("Set as default")).toBeLessThan(html.indexOf("☆ Pin"));
    expect(html.indexOf("☆ Pin")).toBeLessThan(html.lastIndexOf(">Use this system</button>"));
  });

  it("names the system it changes", async () => {
    await openFor([2]);
    expect(render()).toContain(
      `aria-label="Change ${systemNameOf(useGalaxyStore.getState().systems, new Map(), 2)}"`,
    );
  });

  it("names the point and says Place for a new system", async () => {
    await openToCreate(1, -2.5);
    browser().highlight(SOL.name);
    const html = render();

    expect(html).toContain('aria-label="Add a system"');
    expect(html).toContain("New system at 1.00, -2.50");
    expect(html).toContain(">Place</button>");
  });

  it("says it is reading until the initializers and the special systems land", async () => {
    mockedIpc.getInitializers.mockReturnValue(new Promise(() => undefined));
    useGameDataStore.setState({ initializers: WAITING });
    await openToCreate(0, 0);
    expect(render()).toContain("Reading the systems…");
    useGameDataStore.setState({ initializers: ready(LIST) });
    expect(render()).not.toContain("Reading the systems…");
    browser().openToCreate(0, 0);
    expect(render()).toContain("Reading the systems…");
  });

  it("says so when the search matches nothing", async () => {
    await openToCreate(0, 0);
    browser().setQuery("no_such_thing");
    browser().setGroup("empire");
    expect(render()).toContain("Nothing found.");
  });

  it("caps the list and counts the rows it left out", async () => {
    const long = Array.from({ length: 305 }, (_, i) => entry(`init_${String(i).padStart(3, "0")}`));
    useGameDataStore.setState({ initializers: ready(long) });
    await openToCreate(0, 0);
    const html = render();

    expect(rowKeys(html)).toHaveLength(300);
    expect(rowKeys(html)[0]).toBe(RANDOM_KEY);
    expect(html).toContain("6 more — refine the search.");
  });
});

describe("the keys", () => {
  let keys: string[];

  beforeEach(async () => {
    await openToCreate(0, 0);
    keys = rowKeys(render());
    expect(keys).toHaveLength(LIST.length + 1);
    browser().highlight(keys[0]);
  });

  it("move the highlight a row, a page and to either end", () => {
    const at = () => keys.indexOf(browser().highlighted ?? "");
    expect(at()).toBe(0);

    expect(press("ArrowDown").preventDefault).toHaveBeenCalled();
    expect(at()).toBe(1);
    press("ArrowUp");
    expect(at()).toBe(0);
    press("ArrowUp");
    expect(at()).toBe(0);
    press("PageDown");
    expect(at()).toBe(10);
    press("PageDown");
    expect(at()).toBe(keys.length - 1);
    press("PageUp");
    expect(at()).toBe(keys.length - 11);
    press("Home");
    expect(at()).toBe(0);
    press("End");
    expect(at()).toBe(keys.length - 1);
  });

  it("leave a key the list does not move on alone", () => {
    expect(press("x").preventDefault).not.toHaveBeenCalled();
    expect(browser().highlighted).toBe(RANDOM_KEY);
  });

  it("leave Home and End typed in the search to the field", () => {
    press("ArrowDown");
    // The static renderer attaches no ref, so the search's own ref is null.
    expect(press("Home", { target: null }).preventDefault).not.toHaveBeenCalled();
    expect(press("End", { target: null }).preventDefault).not.toHaveBeenCalled();
    expect(browser().highlighted).toBe(keys[1]);

    press("ArrowDown", { target: null });
    expect(browser().highlighted).toBe(keys[2]);
  });

  it("leave keys typed into another field alone", () => {
    const field = Object.assign(new (globalThis.HTMLElement as unknown as new () => object)(), {
      tagName: "INPUT",
    });
    press("ArrowDown", { target: field });
    press("Enter", { target: field });
    expect(browser().highlighted).toBe(RANDOM_KEY);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("Shift+Enter keeps the browser open over systems it changes, and Enter closes it", async () => {
    await openFor([2]);
    browser().highlight(SOL.name);
    press("Enter", { shift: true });
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
    expect(browser().open).toBe(true);
    expect(browser().recent).toEqual([SOL.name]);

    press("Enter");
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(2));
    await until(() => expect(browser().open).toBe(false));
  });

  it("Ctrl+D pins and unpins the highlighted row, and never random", () => {
    expect(press("d", { ctrl: true }).preventDefault).toHaveBeenCalled();
    expect(browser().pinned).toEqual([]);

    browser().highlight(SOL.name);
    press("D", { ctrl: true });
    expect(browser().pinned).toEqual([SOL.name]);
    press("d", { meta: true });
    expect(browser().pinned).toEqual([]);

    expect(press("ArrowDown", { ctrl: true }).preventDefault).not.toHaveBeenCalled();
    expect(browser().highlighted).toBe(SOL.name);
  });
});

describe("the buttons", () => {
  beforeEach(async () => {
    const systems = new Map(useGalaxyStore.getState().systems);
    systems.set(2, { ...systems.get(2)!, initializer: SOL.name });
    useGalaxyStore.setState({ systems });
    await openFor([2]);
    expect(browser().highlighted).toBe(SOL.name);
  });

  it("pin the highlighted row from the foot and from the row", () => {
    render();
    drawnButton("☆ Pin").onClick();
    expect(browser().pinned).toEqual([SOL.name]);

    render();
    drawnButton(`Unpin ${SOL.name}`).onClick();
    expect(browser().pinned).toEqual([]);
  });

  it("set and clear this machine's default", () => {
    render();
    drawnButton("Set as default").onClick();
    expect(browser().defaultKey).toBe(SOL.name);

    render();
    drawnButton("Clear default").onClick();
    expect(browser().defaultKey).toBe(null);
  });

  it("assign the highlighted row", async () => {
    browser().highlight(HOME.name);
    render();
    drawnButton("Use this system").onClick();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenCalledWith({
        type: "SetInitializer",
        system: 2,
        initializer: HOME.name,
      }),
    );
  });

  it("close the browser", () => {
    render();
    drawnButton("Close").onClick();
    expect(browser().open).toBe(false);
  });
});

describe("the rows and the search", () => {
  const row = (key: string) =>
    lastDrawn(
      ({ type, props }) => type === "div" && props.id === `ib-row-${key}`,
      `row ${key}`,
    ) as { onMouseDown(e: unknown): void; onDoubleClick(): void };

  beforeEach(async () => {
    await openFor([2]);
    browser().highlight(RANDOM_KEY);
  });

  it("highlight a row on mouse down, keeping the focus where it is", () => {
    render();
    const e = { preventDefault: vi.fn() };
    row(SOL.name).onMouseDown(e);
    expect(e.preventDefault).toHaveBeenCalled();
    expect(browser().highlighted).toBe(SOL.name);
  });

  it("assign a row on double click and close", async () => {
    browser().highlight(SOL.name);
    render();
    row(SOL.name).onDoubleClick();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenCalledWith({
        type: "SetInitializer",
        system: 2,
        initializer: SOL.name,
      }),
    );
    await until(() => expect(browser().open).toBe(false));
  });

  it("send what is typed in the search to the query", () => {
    render();
    const search = lastDrawn(
      ({ type, props }) => type === "input" && props.type === "search",
      "the search",
    ) as { onChange(e: unknown): void };
    search.onChange({ currentTarget: { value: "sol" } });
    expect(browser().query).toBe("sol");
  });
});

describe("what a row and its detail say", () => {
  /** The words of the row `key`, and of the detail pane. */
  const words = (key: string) => {
    const html = render();
    const [, row] = html.split(`id="ib-row-${key}"`);
    return shown(`<div ${row.split('role="option"')[1]}`);
  };
  const detail = () => shown(render().split('class="browse-detail as-detail"')[1]);

  it("give its name, what it holds, how many the map has and where it stands", async () => {
    const systems = new Map(useGalaxyStore.getState().systems);
    for (const id of [1, 2]) systems.set(id, { ...systems.get(id)!, initializer: SOL.name });
    useGalaxyStore.setState({ systems });
    const named = (label: string, mod_name: string | null = null) => ({
      label: msgOf(label),
      mod_name,
    });
    useGameDataStore.setState({
      initializers: ready([
        { ...SOL, ...named("Sol"), planet_span: { min: 8, max: 8 }, belts: 1 },
        { ...VARIED, ...named("Arcadia", "More Stars") },
      ]),
    });
    browser().setDefault(VARIED.name);
    await openFor([2]);
    expect(words(SOL.name)).toContain("Sol 8 planets · 1 belt Current 2 on this map");
    expect(words(VARIED.name)).toContain("Arcadia 2 to 5 planets · 1 belt · More Stars Default");
    expect(words(RANDOM_KEY)).toContain("Random system Picked when the game starts");
    expect(detail()).toContain(
      "sol_system common/solar_system_initializers/misc_system_initializers.txt",
    );
    expect(detail()).toContain("On this map 2 systems");
  });

  it("offer Shuffle, and say the picture is an example, only where another roll can differ", async () => {
    const EXAMPLE = "This is an example. The game rolls its own when it creates the galaxy.";
    await openToCreate(0, 0);
    const says = (key: string) => {
      browser().highlight(key);
      const html = render();
      return [html.includes(EXAMPLE), html.includes(">Shuffle</button>")];
    };
    expect(says(VARIED.name)).toEqual([true, true]);
    expect(says(RANDOM_KEY)).toEqual([true, true]);
    expect(says(SOL.name)).toEqual([false, false]);
  });
});

describe("a special system in the browser", () => {
  const SPAN = { planets: { min: 1, max: 6 } };
  const planet = (id: number, called: string): PlanetSummary =>
    planetSummary({
      id,
      name: nameOf(called),
      name_key: called,
      class: "pc_barren",
      role: "planet",
    });
  const detail = () => shown(render().split('class="browse-detail as-detail"')[1]);

  /** Highlights the special system `pick`, once an example of it with two planets is shown. */
  async function highlighted(pick: SpecialPick) {
    mockedIpc.getSpecialLayouts.mockResolvedValue([pick]);
    mockedIpc.showNewSystems.mockResolvedValue([
      {
        node: placedNode(6, 0, 0),
        details: systemDetails({ planets: [planet(110, "World 1"), planet(111, "World 2")] }),
        roll: null,
      },
    ]);
    useGameDataStore.setState({ initializers: ready([entry(pick.layout.key)]) });
    await openToCreate(0, 0);
    browser().highlight(pick.layout.key);
    await until(() => expect(browser().shown?.key).toBe(pick.layout.key));
  }

  it("says how many planets the example has, of how many it could have", async () => {
    await highlighted(specialPick("ranged", "Ranged", {}, SPAN, true));
    expect(detail()).toContain("Planets 2, from a possible 1 to 6");
  });

  it("names the planets of one the game can't change", async () => {
    await highlighted(specialPick("still", "Still", {}, { planets: { min: 2, max: 2 } }));
    expect(detail()).toContain("Planets World 1, World 2");
  });

  it("isn't said to be in the galaxy already over the very system that has it", async () => {
    const pick = specialPick("spire", "Spire", { in_galaxy: 1 }, { in_galaxy: 1 });
    const systems = new Map(useGalaxyStore.getState().systems);
    systems.set(2, { ...systems.get(2)!, initializer: "spire" });
    useGalaxyStore.setState({ systems });
    await highlighted(pick);
    const NOTE = "Already in this galaxy (1). You can still place it.";
    expect(detail()).toContain(NOTE);
    expect(render()).toContain("as-tag warn");
    browser().close();
    await openFor([2]);
    expect(browser().highlighted).toBe("spire");
    expect(detail()).not.toContain(NOTE);
    expect(render()).not.toContain("as-tag warn");
    await openFor([1]);
    browser().highlight("spire");
    expect(detail()).toContain(NOTE);
  });

  it("leaves what its script plants to the game, and shows its DLC as a tag only", async () => {
    await highlighted(
      specialPick(
        "seddom",
        "Seddom",
        { dlc: { name: "Cosmic Storms", met: false } },
        {
          comes_with: [{ kind: "anomaly", key: "BREACHSEALER_CAT", name: "Breachsealer" }],
          comes_without: ["ambient_objects"],
        },
      ),
    );
    const html = render();
    expect(html).toContain('<span class="as-tag" title="Cosmic Storms">DLC</span>');
    expect(html).not.toContain("Needs Cosmic Storms");
    expect(html).not.toContain("Add its anomalies");
    expect(shown(html)).not.toMatch(/Comes with/);
  });
});

it("says how many systems symmetry adds, and that it leaves a cluster alone", async () => {
  useToolStore.setState({ symmetry: { kind: "rotate", n: 3 } });
  mockedIpc.getSpecialClusters.mockResolvedValue([
    clusterPick({ key: "ratlings", label: msgOf("Ratlings") }),
  ]);
  mockedIpc.rollSpecialCluster.mockResolvedValue({ members: [], lanes: [] });
  await openToCreate(0, 600);
  const ADDS = "Symmetry places 3 systems in all, each rolled on its own.";
  const says = (key: string) => {
    browser().highlight(key);
    const html = shown(render());
    return [ADDS, "Symmetry doesn't copy a cluster."].filter((note) => html.includes(note));
  };
  expect(says(SOL.name)).toEqual([ADDS]);
  expect(says("cluster:ratlings")).toEqual(["Symmetry doesn't copy a cluster."]);
  browser().close();
  await openFor([2]);
  expect(says(SOL.name)).toEqual([]);
  useToolStore.setState({ symmetry: { kind: "off" } });
});

describe("the bodies an initializer places", () => {
  it("are counted as the list holds them, asteroids apart from planets", async () => {
    const heading = async (
      planets: string[],
      planet: [number, number],
      asteroid: [number, number],
    ) => {
      const list = planets.map((c) => initPlanetView({ class: c }));
      const span = ([min, max]: [number, number]) => ({ min, max });
      const view = {
        ...SOL,
        planets: list,
        planet_span: span(planet),
        asteroid_span: span(asteroid),
      };
      useGameDataStore.setState({ initializers: ready([view]) });
      await openToCreate(0, 0);
      browser().highlight(SOL.name);
      return /▸ ([^<]*?) Usage/.exec(shown(render()))?.[1];
    };
    expect(await heading(["pc_asteroid", "pc_ice_asteroid"], [0, 0], [10, 14])).toBe(
      "10 to 14 asteroids",
    );
    expect(await heading(["pc_arid", "pc_asteroid"], [4, 10], [1, 1])).toBe(
      "4 to 10 planets · 1 asteroid",
    );
    expect(await heading(["pc_arid"], [1, 1], [0, 0])).toBe("1 planet");
  });

  it("each say how many there are, as a range where the game rolls it", async () => {
    useInspectorStore.setState({ sections: {} });
    useInspectorStore.getState().toggleSection("initializer_bodies", true);
    const body = (min: number, max: number, name: string) =>
      initPlanetView({ name, class: "pc_arid", count: { min, max } });
    const planets = [body(1, 4, "A"), body(3, 3, "B"), body(1, 1, "C"), body(0, 1, "D")];
    useGameDataStore.setState({ initializers: ready([{ ...SOL, planets }]) });
    await openToCreate(0, 0);
    browser().highlight(SOL.name);
    const counts = render().split("ins-block-count").slice(1);
    expect(counts.map((html) => /([^<>]+)<\/span>/.exec(html)?.[1])).toEqual([
      "1 to 4",
      "×3",
      "0 to 1",
    ]);
  });

  it("are folded under how many there are, and stay open once opened", async () => {
    useInspectorStore.setState({ sections: {} });
    const planets = ["pc_arid", "pc_barren", "pc_frozen"].map((c) => initPlanetView({ class: c }));
    useGameDataStore.setState({
      initializers: ready([
        { ...SOL, planets, planet_span: { min: 3, max: 3 } },
        { ...VARIED, planets: planets.slice(1) },
      ]),
    });
    await openToCreate(0, 0);
    browser().highlight(SOL.name);
    const bodies = () => render().match(/class="ins-prow static"/g)?.length ?? 0;
    expect(shown(render())).toContain("▸ 3 planets");
    expect(bodies()).toBe(0);

    useInspectorStore.getState().toggleSection("initializer_bodies", true);
    expect(bodies()).toBe(3);
    browser().highlight(VARIED.name);
    expect(shown(render())).toContain("▾ 2 to 5 planets");
    expect(bodies()).toBe(2);
  });
});

describe("a held Enter", () => {
  it("places one system", async () => {
    await openToCreate(0, 0);
    browser().highlight(SOL.name);
    render();
    const onKeyDown = drawnBrowseKeys();
    const down = (repeat: boolean) =>
      onKeyDown({ key: "Enter", repeat, shiftKey: true, target: {}, preventDefault: vi.fn() });
    down(false);
    await until(() => expect(browser().recent).toEqual([SOL.name]));
    down(true);
    down(true);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });
});

describe("the group tree", () => {
  const tree = () =>
    lastDrawn(
      ({ props }) => props.role === "listbox" && props["aria-label"] === "Groups of systems",
      "the group tree",
    ) as { onKeyDown: KeyHandler };

  it("selects a group by its button and moves between them with the arrows", async () => {
    await openToCreate(0, 0);
    render();
    tree().onKeyDown({ key: "ArrowDown", preventDefault: vi.fn(), stopPropagation: vi.fn() });
    const first = browser().group;
    expect(first).not.toBe(null);

    render();
    tree().onKeyDown({ key: "Home", preventDefault: vi.fn(), stopPropagation: vi.fn() });
    expect(browser().group).toBe(null);

    render();
    const groupButton = lastDrawn(
      ({ type, props }) => type === "button" && props.role === "option",
      "a group",
    ) as { onClick(): void };
    groupButton.onClick();
    expect(browser().group).not.toBe(null);
    expect(browser().group).not.toBe(first);
  });
});
