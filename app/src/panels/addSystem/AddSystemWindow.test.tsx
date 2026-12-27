import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { SpecialPick } from "../../generated/SpecialPick";
import { COMMON_GROUP, SPECIAL_GROUP, STARS_GROUP } from "../../lib/addSystemRows";
import { failed, ready } from "../../lib/read";
import { rolledSystems } from "../../lib/specialPicks";
import { bindStores } from "../../store/bindStores";
import { editResult, SCENARIO_RESULT } from "../../store/fixture";
import { specialLinksNow } from "../../store/galaxy/specialLinks";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import { useToolStore } from "../../store/toolStore";
import {
  arrangement,
  pickSummary as summary,
  placedNode,
  planetClassView,
  planetSummary,
  regularStarView,
  starClassView,
  systemDetails,
} from "../../test/builders";
import { drawnButton, drawnCheckbox, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import {
  ARBOREAL,
  groupLabels,
  LEADER,
  LEADER_KEY,
  linksAt,
  METAL,
  openPicker,
  openSave,
  picker,
  PICKS,
  press,
  RATLINGS_KEY,
  REFUSED,
  render,
  ROLL,
  rolledWith,
  rowKeys,
  SAME_POINT,
  SEDDOM,
  SOL,
  stored,
} from "./windowFixture";

bindStores();

beforeEach(openSave);

describe("the Add a system window", () => {
  it("draws nothing until the menu opens it", () => {
    expect(render()).toBe("");
  });

  it("covers the map, and names the right-clicked point", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    const html = render();
    expect(html).toMatch(/role="dialog" aria-modal="true" aria-label="Add a system"/);
    expect(html).toContain("browse-scrim");
    expect(html).toContain("New system at -50.00, -20.00");
  });

  it("stays open with why its rows couldn't be read, and reads them again when asked", async () => {
    const layouts = await mockedIpc.getSpecialLayouts();
    mockedIpc.getSpecialLayouts.mockRejectedValueOnce(new Error("busy"));
    picker().openAt({ x: -50, y: -20 }, SPECIAL_GROUP);
    expect(render()).toContain("Reading the systems…");
    await until(() => expect(picker().special).toEqual(failed("busy")));
    expect(picker().point).not.toBeNull();
    const html = render();
    expect(html).toContain("Couldn&#x27;t read this list: busy");
    expect(html).not.toContain("Nothing found.");

    drawnButton("Try again").onClick();
    await until(() => expect(picker().special.kind).toBe("ready"));
    expect(rowKeys(render()).length).toBeGreaterThanOrEqual(layouts.length);
  });

  it("stays open on the row picked while the game data is read again, and on nothing once it is gone", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().setQuery("r");
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).not.toBeNull());
    const listed = rowKeys(render());
    const { seed } = picker();

    let answer: (picks: SpecialPick[]) => void = () => undefined;
    mockedIpc.getSpecialLayouts.mockReturnValueOnce(new Promise((done) => (answer = done)));
    useGameDataStore.setState({ version: 1 });
    expect(rowKeys(render())).toEqual(listed);
    answer(PICKS.slice(1));
    await until(() => expect(rowKeys(render())).toEqual(listed.filter((key) => key !== "ring")));
    await until(() => expect(rolledWith()).toEqual([seed, seed]));
    await flush();
    expect(picker()).toMatchObject({ query: "r", highlighted: RATLINGS_KEY });
    expect(drawnButton("Place").disabled).toBe(false);

    mockedIpc.getSpecialClusters.mockResolvedValue([LEADER]);
    useGameDataStore.setState({ version: 2 });
    await until(() => expect(rowKeys(render())).not.toContain(RATLINGS_KEY));
    expect(render()).toContain("Nothing highlighted.");
    expect(drawnButton("Place").disabled).toBe(true);
    expect(picker().point).not.toBeNull();

    useGameDataStore.setState({ status: "idle" });
    expect(picker().point).toBeNull();
  });

  it("groups the clusters and layouts, pinned and recent first, each group in label order", async () => {
    useAddSystemStore.setState({ pinned: ["metal"], recent: [RATLINGS_KEY, "ring", "gone"] });
    await openPicker({ x: -50, y: -20 });
    const html = render();

    expect(groupLabels(html)).toEqual([
      "All",
      "Pinned",
      "Recent",
      "My systems",
      "Special systems",
      "Unique",
      "Clusters",
      "Other",
      "Alpha Mod",
      "Zeta Mod",
    ]);
    expect(shown(html)).toContain("All 8");
    expect(rowKeys(html)).toEqual([
      "wooden",
      RATLINGS_KEY,
      LEADER_KEY,
      "metal",
      "ring",
      "breachsealer_system",
      "sol_system",
      "story",
    ]);

    picker().setGroup("pinned");
    expect(rowKeys(render())).toEqual(["metal"]);
    picker().setGroup("other");
    expect(rowKeys(render())).toEqual(["wooden", "metal"]);
    picker().setGroup("recent");
    expect(rowKeys(render())).toEqual([RATLINGS_KEY, "ring"]);
  });

  it("filters the rows by name", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().setQuery("  WOR ");
    expect(rowKeys(render())).toEqual(["wooden"]);
    picker().setQuery("nothing like it");
    expect(render()).toContain("Nothing found.");
  });

  it("shows and places nothing while the search leaves no row", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    picker().setQuery("nothing like it");
    const html = render();
    expect(html).toContain("Nothing highlighted.");
    expect(html).not.toContain("New system at");
    expect(drawnButton("Place").disabled).toBe(true);
    expect(drawnButton("☆ Pin").disabled).toBe(true);

    drawnButton("☆ Pin").onClick();
    expect(picker().pinned).toEqual([]);
    press("Enter");
    expect(mockedIpc.addSpecialSystem).not.toHaveBeenCalled();
  });

  it("marks a layout already in the galaxy, a DLC the save has and one it lacks", async () => {
    await openPicker({ x: -50, y: -20 });
    const html = render();
    const tag = (words: string) =>
      html.match(new RegExp(`class="as-tag[^"]*">${words}<`, "g"))?.length;
    expect(tag("In this galaxy")).toBe(2);
    expect(tag("Unique")).toBe(2);
    expect(shown(html)).toContain("Junk Ratlings 3 systems");
    expect(shown(html)).toContain("Legendary Leader 4 systems");
    expect(html).toContain('<span class="as-tag" title="Distant Stars">DLC</span>');
    expect(html).toContain('<span class="as-tag" title="Cosmic Storms">DLC</span>');
    expect(html).toContain("Needs Cosmic Storms, which this save doesn&#x27;t have");
  });

  it("says that symmetry doesn't copy a special system", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 4 } });
    await openPicker({ x: -50, y: -20 });
    for (const key of [METAL.layout.key, RATLINGS_KEY]) {
      picker().highlight(key);
      expect(shown(render())).toContain("Symmetry doesn't copy special systems.");
    }
  });

  it("shows the option only for a layout that comes with something", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SEDDOM.layout.key);
    let html = render();
    expect(html).toContain("Add its anomalies, dig sites and megastructures");
    expect(shown(html)).toContain("Comes with Breachsealer");
    expect(shown(html)).toContain("Comes without debris, wrecks and storms");

    picker().highlight(METAL.layout.key);
    html = render();
    expect(html).not.toContain("Add its anomalies");
  });

  it("says when the galaxy's own copy keeps the event chain, and what is not added", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SOL.layout.key);
    const html = render();
    expect(html).toContain(
      '<div class="pick-note warn">Vega already has this event chain, so it stays there.</div>',
    );
    expect(shown(html)).toContain("Comes without a pre-FTL civilisation");
  });

  it("places the highlighted layout at the point and closes, noting it as recent", async () => {
    picker().setJoin(true);
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    render();
    drawnButton("Place").onClick();

    await until(() => expect(picker().point).toBeNull());
    const [seed, x, y, key, extras, links] = mockedIpc.addSpecialSystem.mock.calls[0];
    expect(Number.isSafeInteger(seed)).toBe(true);
    expect([x, y, key, extras]).toEqual([-50, -20, "metal", true]);
    expect(links).toEqual(linksAt(-50, -20));
    expect(links.length).toBeGreaterThan(0);
    expect(picker().recent).toEqual(["metal"]);
  });

  it("joins to nearby systems only when told to, and remembers it", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    expect(render()).toContain("Join to nearby systems");
    expect(picker().join).toBe(false);
    picker().setJoin(true);
    expect(stored.get("sgf.special.join")).toBe("true");
    picker().setJoin(false);
    expect(stored.get("sgf.special.join")).toBe("false");

    render();
    drawnButton("Place").onClick();
    await until(() => expect(mockedIpc.addSpecialSystem).toHaveBeenCalledTimes(1));
    expect(mockedIpc.addSpecialSystem.mock.calls[0][5]).toEqual([]);
  });

  it("places on Enter and on a double click", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    press("Enter");
    await until(() => expect(mockedIpc.addSpecialSystem).toHaveBeenCalledTimes(1));

    await openPicker({ x: -50, y: -20 });
    render();
    (
      lastDrawn(({ props }) => props.id === "as-row-metal", "the row") as { onDoubleClick(): void }
    ).onDoubleClick();
    await until(() => expect(mockedIpc.addSpecialSystem).toHaveBeenCalledTimes(2));
  });

  it("sends the option to the add, lists the plantings as left out without it, and remembers it", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SEDDOM.layout.key);
    render();
    (drawnCheckbox() as unknown as { onChange(e: unknown): void }).onChange({
      currentTarget: { checked: false },
    });
    expect(picker().extras).toBe(false);
    expect(stored.get("sgf.special.extras")).toBe("false");

    const html = render();
    expect(shown(html)).not.toContain("Comes with Breachsealer");
    expect(shown(html)).toContain("Comes without Breachsealer, debris, wrecks and storms");

    drawnButton("Place").onClick();
    await until(() => expect(mockedIpc.addSpecialSystem).toHaveBeenCalledTimes(1));
    expect(mockedIpc.addSpecialSystem.mock.calls[0].slice(1, 5)).toEqual([
      -50,
      -20,
      "breachsealer_system",
      false,
    ]);
  });

  it("shows why a refused point can't take a system, and won't place there", async () => {
    await openPicker({ x: 0, y: 0 });
    picker().highlight(METAL.layout.key);
    const html = render();
    expect(html).toMatch(/>[^<]+ is already at this point</);
    expect(drawnButton("Place").disabled).toBe(true);

    press("Enter");
    expect(mockedIpc.addSpecialSystem).not.toHaveBeenCalled();
  });
});

describe("a star in the window", () => {
  const CLASSES = [
    regularStarView("sc_g", "pc_g_star"),
    starClassView("sc_o", "pc_o_star"),
    starClassView("sc_pair", "pc_g_star", "pc_o_star"),
  ];

  beforeEach(() => {
    useGameDataStore.setState({
      starClasses: new Map(CLASSES.map((c) => [c.key, c])),
      rolledStarClasses: ready(
        CLASSES.map(({ key }) => ({ key, label: `Named ${key}`, odds: 1, randomOdds: 1 })),
      ),
      arrangements: ready([arrangement("binary_1", 2, "Close pair", 1)]),
      planetClasses: new Map(
        [
          planetClassView("pc_g_star"),
          planetClassView("pc_barren", false),
          planetClassView("pc_rock", false, null, { asteroid: true }),
        ].map((c) => [c.key, c]),
      ),
    });
    mockedIpc.getAddSystemPicks.mockResolvedValue({
      random: summary(),
      star_classes: [
        {
          key: "sc_g",
          name: "Class G",
          summary: summary({ planets: { min: 3, max: 8 }, in_galaxy: 12 }),
        },
      ],
      special: [],
      clusters: [],
    });
    mockedIpc.showNewSystems.mockResolvedValue([
      {
        node: placedNode(6, -50, -20),
        details: systemDetails({
          planets: [
            planetSummary({ id: 1, class: "pc_g_star", role: "primary" }),
            planetSummary({ id: 2, class: "pc_barren" }),
            planetSummary({ id: 3, class: "pc_barren", role: "moon", moon: true }),
            planetSummary({ id: 4, class: "pc_rock" }),
            planetSummary({ id: 5, class: "pc_barren" }),
          ],
        }),
        roll: null,
      },
    ]);
  });

  it("stands with the special systems in one tree, a random system first in its group", async () => {
    await openPicker({ x: -50, y: -20 }, COMMON_GROUP);
    let html = render();
    expect(groupLabels(html).slice(0, 6)).toEqual([
      "All",
      "My systems",
      "Common stars",
      "All stars",
      "One star",
      "Two stars",
    ]);
    expect(rowKeys(html)).toEqual(["star:sc_g"]);
    picker().setGroup(STARS_GROUP);
    html = render();
    expect(rowKeys(html)).toEqual(["star:sc_g", "star:sc_o", "stars:2", "star:sc_pair", "stars:3"]);
    expect(shown(html)).toContain("Random binary 3 to 11 planets");
    picker().setGroup(null);
    expect(rowKeys(render())).toHaveLength(13);
    picker().setQuery("breachsealer");
    expect(rowKeys(render())).toEqual(["breachsealer_system"]);
  });

  it("says how many planets the shown system has, of how many it could have", async () => {
    await openPicker({ x: -50, y: -20 }, COMMON_GROUP);
    picker().highlight("star:sc_g");
    await until(() => expect(shown(render())).toContain("Planets 3 to 8 planets"));
    await until(() => expect(shown(render())).toContain("Planets 2, from a possible 3 to 8"));
    expect(shown(render())).toContain("In this galaxy 12 systems");

    mockedIpc.showNewSystems.mockReturnValueOnce(new Promise(() => {}));
    picker().shuffle();
    expect(shown(render())).toContain("Planets 3 to 8 planets");
  });

  it("says what symmetry does with it: how many it places, and nothing on the axis or with it off", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 4 } });
    await openPicker({ x: -50, y: -20 }, COMMON_GROUP);
    picker().highlight("star:sc_g");
    expect(shown(render())).toContain("Symmetry places 4 systems in all, each rolled on its own.");
    useGalaxyStore.getState().applyDelta({ systems: [placedNode(40, 20, -52)] });
    expect(shown(render())).toContain("Symmetry places 3 systems in all, each rolled on its own.");
    expect(shown(render())).toContain("1 copy is left out because it has no room.");

    useToolStore.setState({ symmetry: { kind: "mirror", axis: "y" } });
    await openPicker({ x: 4, y: -40 }, COMMON_GROUP);
    expect(render()).not.toContain("Symmetry");
    expect(shown(render())).toContain("1 copy is left out because it has no room.");
    await openPicker({ x: 0, y: -20 }, COMMON_GROUP);
    expect(render()).not.toContain("Symmetry");
    expect(render()).not.toContain("left out");

    useToolStore.setState({ symmetry: { kind: "off" } });
    await openPicker({ x: -50, y: -20 }, COMMON_GROUP);
    expect(render()).not.toContain("Symmetry");
  });

  it("is placed as it was shown, and Shuffle shows another", async () => {
    mockedIpc.addRandomSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
    await openPicker({ x: -50, y: -20 }, STARS_GROUP);
    picker().highlight("stars:2");
    await until(() => expect(picker().shown).not.toBeNull());
    render();
    drawnButton("Shuffle").onClick();
    const answered = picker().shown;
    await until(() => expect(picker().shown).not.toBe(answered));
    drawnButton("Place").onClick();
    await until(() => expect(picker().point).toBeNull());
    expect(mockedIpc.addRandomSystem.mock.calls).toEqual([
      [mockedIpc.showNewSystems.mock.calls[1][0], -50, -20, { kind: "stars", count: 2 }, []],
    ]);
  });

  it("can't be placed where its system can't be made, which is said", async () => {
    mockedIpc.showNewSystems.mockRejectedValue(new Error("no such star"));
    await openPicker({ x: -50, y: -20 }, STARS_GROUP);
    picker().highlight("star:sc_o");
    await until(() => expect(render()).toContain(">no such star</div>"));
    expect(drawnButton("Place").disabled).toBe(true);
  });

  it("leaves the window for the star builder, at the same spot", async () => {
    await openPicker({ x: -50, y: -20 }, STARS_GROUP);
    render();
    drawnButton("Build a multi-star system…").onClick();
    expect(picker().point).toBeNull();
    expect(useStarBuilderStore.getState().point).toEqual({ x: -50, y: -20 });
  });
});

describe("a cluster in the window", () => {
  it("rolls its systems round the point and shows them, with Shuffle beside Place", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).toEqual(ROLL));

    expect(mockedIpc.rollSpecialCluster.mock.calls[0]).toEqual([
      picker().seed,
      -50,
      -20,
      "junk_ratlings",
    ]);
    const html = render();
    expect(shown(html)).toContain("Stars Pulsar and Class M Star");
    expect(shown(html)).toContain("Systems Ratling Home, Ruinous Core, Silent Colony");
    expect(html).toContain("3 new systems around -50.00, -20.00");
    expect(html).toContain("ratling_1_1 + ratling_1_2 + ratling_1_3");
    expect(html).not.toContain("Add its anomalies");
    expect(drawnButton("Place").disabled).toBe(false);

    const first = picker().seed;
    drawnButton("Shuffle").onClick();
    await until(() => expect(mockedIpc.rollSpecialCluster).toHaveBeenCalledTimes(2));
    expect(rolledWith()[1]).toBe(picker().seed);
    expect(picker().seed).not.toBe(first);

    picker().highlight(METAL.layout.key);
    expect(picker().roll).toBeNull();
    expect(render()).not.toContain("Shuffle");
  });

  it("places the systems as rolled, and notes the cluster as recent", async () => {
    picker().setJoin(true);
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).not.toBeNull());
    press("Enter");

    await until(() => expect(picker().point).toBeNull());
    const links = specialLinksNow(rolledSystems(ROLL));
    expect(links.length).toBeGreaterThan(0);
    expect(mockedIpc.addSpecialCluster.mock.calls).toEqual([
      [rolledWith()[0], -50, -20, "junk_ratlings", true, links],
    ]);
    expect(mockedIpc.addSpecialSystem).not.toHaveBeenCalled();
    expect(picker().recent).toEqual([RATLINGS_KEY]);
  });

  it("names a system that can't go where it was rolled, and won't place until a shuffle fits", async () => {
    mockedIpc.rollSpecialCluster.mockResolvedValueOnce(REFUSED);
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).toEqual(REFUSED));

    const html = render();
    expect(shown(html)).toContain(`Silent Colony: ${SAME_POINT}`);
    const place = drawnButton("Place") as { disabled?: boolean; title?: string };
    expect(place.disabled).toBe(true);
    expect(place.title).toBe(`Silent Colony: ${SAME_POINT}`);
    expect(await picker().place()).toBe(false);

    picker().shuffle();
    await until(() => expect(picker().roll).toEqual(ROLL));
    render();
    expect(drawnButton("Place").disabled).toBe(false);
    expect(mockedIpc.addSpecialCluster).not.toHaveBeenCalled();
  });

  it("keeps the newest roll when an older one answers late", async () => {
    let answer!: (roll: ClusterRoll) => void;
    mockedIpc.rollSpecialCluster.mockReturnValueOnce(new Promise((done) => (answer = done)));
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(mockedIpc.rollSpecialCluster).toHaveBeenCalledOnce());
    picker().shuffle();
    await until(() => expect(picker().roll).toEqual(ROLL));

    answer(REFUSED);
    await flush();
    expect(picker().roll).toEqual(ROLL);
  });

  it("says when the galaxy's own copies keep the event chain, and offers the option for what it plants", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(LEADER_KEY);
    await until(() => expect(picker().roll).not.toBeNull());
    const html = render();
    expect(html).toContain(
      "The Legendary Leader&#x27;s sites are already in this galaxy, so their event chain stays with those.",
    );
    expect(html).toContain("Add its anomalies, dig sites and megastructures");
    expect(html).toContain("4 new systems around -50.00, -20.00");
  });
});

describe("the window in a scenario", () => {
  beforeEach(async () => {
    await openWith(SCENARIO_RESULT);
  });

  it("leaves what each script plants to the game, and shows a DLC as a tag only", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SEDDOM.layout.key);
    let html = render();
    expect(html).not.toContain("Add its anomalies");
    expect(shown(html)).not.toContain("Comes with");
    expect(shown(html)).not.toContain("Comes without");
    expect(html).not.toContain("Needs Cosmic Storms");
    expect(html.match(/<span class="as-tag" title="Cosmic Storms">DLC<\/span>/g)).toHaveLength(2);

    picker().highlight(ARBOREAL.layout.key);
    html = render();
    expect(html).not.toContain("so its events won&#x27;t run");
  });

  it("leaves out a cluster's systems, which the game names itself", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).not.toBeNull());
    const html = shown(render());
    expect(html).not.toContain("Systems ratling_1_1");
    expect(html).toContain("ratling_1_1 + ratling_1_2 + ratling_1_3");
  });

  it("offers no star, no builder, and no Shuffle for a system the game rolls", async () => {
    await openPicker({ x: -50, y: -20 }, COMMON_GROUP);
    picker().highlight(METAL.layout.key);
    const html = render();
    expect(groupLabels(html).slice(0, 2)).toEqual(["All", "Special systems"]);
    expect(rowKeys(html)).toHaveLength(8);
    expect(html).not.toContain("Build a multi-star system…");
    expect(html).not.toContain("Shuffle");
  });

  it("leaves out the Clusters group when the scenario offers none", async () => {
    mockedIpc.getSpecialClusters.mockResolvedValue([]);
    await openPicker({ x: -50, y: -20 });
    expect(groupLabels(render())).not.toContain("Clusters");
  });

  it("places a layout at any spot", async () => {
    await openPicker({ x: 3, y: 0 });
    picker().highlight(METAL.layout.key);
    render();
    expect(drawnButton("Place").disabled).toBe(false);
    drawnButton("Place").onClick();
    await until(() => expect(mockedIpc.addSpecialSystem).toHaveBeenCalledTimes(1));
    expect(mockedIpc.addSpecialSystem.mock.calls[0].slice(1, 4)).toEqual([3, 0, "metal"]);
  });
});
