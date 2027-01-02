import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

const UNMADE = new Set<string>();
vi.mock("../useTextureUrl", () => ({
  useTextureUrl: ([key]: readonly string[]) => key,
  useFirstMakeable: (keys: readonly string[]) => keys.findIndex((key) => !UNMADE.has(key)),
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { GAME_DATA_SCOPED } from "../../store/resetScopes";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { useStarPickerStore, type StarOffer } from "../../store/pickers/starPickerStore";
import { resetStores } from "../../store/storeFixture";
import { useToolStore } from "../../store/toolStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useStarBuilderStore } from "../../store/pickers/starBuilderStore";
import {
  byId,
  pickSummary,
  placedNode,
  regularStarView,
  starClassView,
  starType,
} from "../../test/builders";
import { drawnBrowseKeys, drawnButton, drawnBy, lastDrawn } from "../../test/drawn";
import { stubPrefs } from "../../test/prefs";
import { GroupTree, type GroupTreeProps } from "../browseDialog/GroupTree";
import { StarPicker } from "./StarPicker";
import { ready, valueOf } from "../../lib/read";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";

stubPrefs(new Map());

const VIEWS = [
  regularStarView("sc_g", "pc_g_star"),
  starClassView("sc_m", "pc_m_star"),
  starClassView("sc_o", "pc_o_star"),
  starClassView("sc_binary_1", "pc_g_star", "pc_m_star"),
];
const NAMES = new Map([
  ["pc_g_star", "G Star"],
  ["pc_m_star", "M Star"],
  ["pc_o_star", "O Star"],
]);
const LABELS: Record<string, string> = {
  sc_g: "Class G",
  sc_m: "Class M",
  sc_o: "Class O",
  sc_binary_1: "Binary Stars",
};

const html = () => drawnBy(() => renderToStaticMarkup(<StarPicker />));
/** The names the open picker lists, in order. */
const rows = (text: string) => [...text.matchAll(/id="star-row-([^"]+)"/g)].map((m) => m[1]);
const picker = () => useStarPickerStore.getState();
const onPick = vi.fn();
const openOne = (offer: StarOffer, highlighted: string | null = null) =>
  picker().open({ kind: "one", offer, onPick }, highlighted);
const ROLLED: StarOffer = { kind: "rolled" };
const stars = () => useToolStore.getState().shapeMemory.stars;
/** A system filed under `starClass` that lists `bodies`. */
const holding = (id: number, starClass: string, ...bodies: string[]) => ({
  ...placedNode(id, 9 * id, 0),
  star_class: starClass,
  bodies: bodies.map((cls) => ({ class: cls, size: 20 })),
});

/** The install's stars, read by the app and by its generator. */
function load() {
  useGameDataStore.setState({
    status: "ready",
    starClasses: new Map(VIEWS.map((v) => [v.key, v])),
    names: NAMES,
    rolledStarClasses: ready(
      VIEWS.map(({ key }) => ({ key, label: LABELS[key], odds: 1, randomOdds: 1 })),
    ),
  });
}

beforeEach(() => {
  onPick.mockClear();
  resetStores();
  useFileSessionStore.setState({
    status: "ready",
    kind: "save",
    capabilities: SAVE_CAPABILITIES,
  });
  load();
  useToolStore.setState({ tool: "shape", pendingShape: null });
  useToolStore.getState().setShapeStars({ kind: "random" });
});

describe("the star picker", () => {
  it("lists every star in groups by star count, a binary named by its stars", () => {
    openOne(ROLLED);
    const text = html();
    expect(rows(text)).toEqual(["sc_g", "sc_m", "sc_o", "sc_binary_1"]);
    expect(text).toContain("G Star + M Star");
    expect(text).toMatch(/Binaries<\/span><span class="browse-count">1</);

    picker().setQuery("m star");
    expect(rows(html())).toEqual(["sc_binary_1"]);
    picker().setQuery("sc_o");
    expect(rows(html())).toEqual(["sc_o"]);
  });

  it("says what a rolled system holds in the galaxy as it is on opening, and not for a star that only changes", async () => {
    mockedIpc.getAddSystemPicks.mockResolvedValue({
      random: pickSummary(),
      star_classes: [{ key: "sc_o", name: "Class O", summary: pickSummary() }],
      special: [],
      clusters: [],
    });
    openOne(ROLLED, "sc_o");
    expect(html()).not.toContain("browse-fact");
    await until(() => expect(html()).toContain("browse-fact"));
    openOne(ROLLED, "sc_o");
    expect(mockedIpc.getAddSystemPicks).toHaveBeenCalledTimes(2);
    openOne({ kind: "classes", keys: ["sc_o"] }, "sc_o");
    expect(html()).not.toContain("browse-detail");
  });

  it("says why what a system holds couldn't be read, and reads it again", async () => {
    mockedIpc.getAddSystemPicks.mockRejectedValueOnce(new Error("busy"));
    openOne(ROLLED, "sc_o");
    await until(() => expect(html()).toContain("Couldn&#x27;t read this list: busy"));
    expect(html()).toMatch(/class="browse-detail">.*Couldn&#x27;t read this list: busy/);
    mockedIpc.getAddSystemPicks.mockResolvedValue({
      random: pickSummary(),
      star_classes: [{ key: "sc_o", name: "Class O", summary: pickSummary() }],
      special: [],
      clusters: [],
    });
    drawnButton("Try again").onClick();
    await until(() => expect(html()).toContain("browse-fact"));
  });

  it("gives the highlighted star to whoever opened it, and closes", () => {
    openOne(ROLLED, "sc_o");
    html();
    drawnButton("Use this class").onClick();
    expect(onPick).toHaveBeenCalledExactlyOnceWith("sc_o");
    expect(html()).toBe("");
  });

  it("lists only the classes or the star bodies it is offered", () => {
    openOne({ kind: "classes", keys: ["sc_o", "sc_g"] });
    expect(rows(html())).toEqual(["sc_g", "sc_o"]);
    openOne({ kind: "types", keys: ["pc_o_star", "pc_black_hole", "pc_g_star"] });
    expect(rows(html())).toEqual(["pc_g_star", "pc_o_star", "pc_black_hole"]);
  });

  it("chooses a star from its short name, with its picture, how many the save has and what the game says", async () => {
    mockedIpc.getAddSystemPicks.mockResolvedValue({
      random: pickSummary(),
      star_classes: [
        {
          key: "sc_m",
          name: "Class M",
          summary: pickSummary({ star_description: "Small and red." }),
        },
      ],
      special: [],
      clusters: [],
    });
    const names: [string, string][] = [
      ["pc_g_star", "Class G Star"],
      ["pc_m_star", "Class M Star"],
    ];
    useGameDataStore.setState({
      names: new Map(names),
      starTypes: ready(names.map(([key, name]) => ({ ...starType(key), name }))),
    });
    useGalaxyStore.setState({
      systems: byId(
        holding(1, "sc_m", "pc_m_star", "pc_barren"),
        holding(2, "sc_m", "pc_m_star", "pc_m_star"),
        holding(3, "sc_binary_1", "pc_g_star", "pc_m_star"),
        // One star was changed, and the class it is filed under was not.
        holding(4, "sc_g", "pc_m_star"),
      ),
    });
    const types: StarOffer = { kind: "types", keys: ["pc_g_star", "pc_m_star"] };
    picker().open({ kind: "one", offer: types, onPick, use: "Kel" }, "pc_m_star");
    await until(() => expect(html()).toContain("Small and red."));
    const text = html();
    expect([...text.matchAll(/<\/span><span>([^<\d]+)<\/span>/g)].map((m) => m[1])).toEqual([
      "G Star",
      "M Star",
    ]);
    expect(text).toContain('aria-label="What M Star looks like"');
    const counts = [...text.matchAll(/star-picker-count muted">([^<]+)</g)].map((m) => m[1]);
    expect(counts).toEqual(["1 system", "4 systems"]);
    expect(text).toMatch(/Systems with this star<\/span><span>4 systems</);
    expect(text).toContain("For Kel");
    picker().setQuery("class m");
    expect(rows(html())).toEqual(["pc_m_star"]);
    drawnButton("Use this star").onClick();
    expect(onPick).toHaveBeenCalledExactlyOnceWith("pc_m_star");
  });

  it("is named for what it chooses: a star, a star class or a set of stars", () => {
    const titled = (offer: StarOffer) => {
      openOne(offer);
      return /aria-label="(Choose [^"]+)"/.exec(html())?.[1];
    };
    expect(titled({ kind: "types", keys: ["pc_g_star"] })).toBe("Choose a star");
    expect(titled(ROLLED)).toBe("Choose a star class");
    expect(titled({ kind: "classes", keys: ["sc_g"] })).toBe("Choose a star class");
    expect(titled({ kind: "sets", keys: ["sc_binary_1"] })).toBe("Choose a set of stars");
    expect(rows(html())).toEqual(["sc_binary_1"]);
  });

  it("shows a plain star for one with no picture, and for one no class is made of", () => {
    openOne({ kind: "types", keys: ["pc_g_star", "pc_protostar"] });
    const icons = () =>
      [...html().matchAll(/class="star-picker-icon">(.*?)<\/span><span>/g)].map(([, icon]) =>
        icon.includes("<img") ? "picture" : icon.replace(/<[^>]+>/g, ""),
      );
    expect(icons()).toEqual(["picture", "★"]);
    UNMADE.add("star_class:sc_g");
    expect(icons()).toEqual(["★", "★"]);
    UNMADE.clear();
  });

  it("puts black behind a black hole's picture, whose light alone would leave the window's colour", () => {
    openOne({ kind: "types", keys: ["pc_g_star", "pc_black_hole"] }, "pc_g_star");
    const hole = starClassView("sc_black_hole", "pc_black_hole");
    useGameDataStore.setState({ starClasses: new Map([...VIEWS, hole].map((v) => [v.key, v])) });
    expect(html()).not.toContain("star-picker-hole");
    picker().highlight("pc_black_hole");
    expect(html()).toContain("star-picker-hole");
  });

  it("goes back to the builder it was opened from, with nothing picked", () => {
    const types: StarOffer = { kind: "types", keys: ["pc_g_star"] };
    openOne(types);
    html();
    expect(drawnButton("Cancel")).toBeDefined();
    useStarBuilderStore.setState({ point: { x: 1, y: 2 } });
    html();
    drawnButton("Back").onClick();
    expect(picker().picking).toBeNull();
    expect(useStarBuilderStore.getState().point).toEqual({ x: 1, y: 2 });
    expect(onPick).not.toHaveBeenCalled();
  });

  it("keeps a mod's script-only classes out of the list until their group is picked", () => {
    const script = { ...starClassView("sc_field", "pc_o_star"), spawn_odds: 0, localised: false };
    useGameDataStore.setState({
      starClasses: new Map([...VIEWS, script].map((v) => [v.key, v])),
    });
    openOne({ kind: "classes", keys: ["sc_g", "sc_field"] });
    expect(rows(html())).toEqual(["sc_g"]);
    const tree = lastDrawn(({ type }) => type === GroupTree, "the groups");
    const { groups, total, onSelect } = tree as unknown as GroupTreeProps;
    expect(total).toBe(1);
    onSelect(groups[1].id);
    expect(rows(html())).toEqual(["sc_field"]);
  });

  it("ticks the mix's stars, and ticks or unticks all it lists", () => {
    useToolStore.getState().setShapeStars({ kind: "mix", classes: ["sc_g"] });
    picker().open({ kind: "mix" }, "sc_m");
    expect(html()).toContain("1 star ticked");
    const enter = { key: "Enter", target: null, preventDefault() {} };
    drawnBrowseKeys()(enter);
    expect(stars()).toEqual({ kind: "mix", classes: ["sc_g", "sc_m"] });

    picker().setQuery("class m");
    html();
    drawnButton("Untick all listed").onClick();
    expect(stars()).toEqual({ kind: "mix", classes: ["sc_g"] });

    picker().setQuery("");
    html();
    drawnButton("Untick all listed").onClick();
    expect(stars()).toEqual({ kind: "mix", classes: [] });
    picker().setQuery("class");
    html();
    drawnButton("Tick all listed").onClick();
    expect(stars()).toEqual({ kind: "mix", classes: ["sc_g", "sc_m", "sc_o"] });
    expect(picker().picking).toEqual({ kind: "mix" });
    drawnButton("Done").onClick();
    expect(picker().picking).toBeNull();
  });

  it("lists one group, and stays open on it and the star picked when the game data is read again", async () => {
    openOne(ROLLED, "sc_binary_1");
    html();
    const tree = lastDrawn(({ type }) => type === GroupTree, "the groups");
    const { groups, onSelect } = tree as unknown as GroupTreeProps;
    onSelect(groups.find((g) => g.label === "Binaries")!.id);
    expect(rows(html())).toEqual(["sc_binary_1"]);
    // The id holds in any language, so it is not the label.
    expect(picker().group).not.toBe("Binaries");
    mockedIpc.getAddSystemPicks.mockClear();
    for (const reset of GAME_DATA_SCOPED) reset();
    expect(rows(html())).toEqual(["sc_binary_1"]);
    expect(drawnButton("Use this class").disabled).toBe(false);
    expect(mockedIpc.getAddSystemPicks).toHaveBeenCalledOnce();
    await until(() => expect(useGeneratorStore.getState().picks.kind).not.toBe("waiting"));

    const { rolledStarClasses } = useGameDataStore.getState();
    const left = valueOf(rolledStarClasses)!.filter(({ key }) => key !== "sc_binary_1");
    useGameDataStore.setState({ rolledStarClasses: ready(left) });
    picker().setGroup(null);
    expect(rows(html())).toEqual(["sc_g", "sc_m", "sc_o"]);
    expect(drawnButton("Use this class").disabled).toBe(true);
  });

  it("closes once there is no game data to list stars from", () => {
    openOne(ROLLED, "sc_g");
    useGameDataStore.setState({ status: "error" });
    for (const reset of GAME_DATA_SCOPED) reset();
    expect(picker().picking).toBeNull();
  });
});
