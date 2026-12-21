import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useGeneratorStore } from "../../store/generatorStore";
import { GAME_DATA_SCOPED } from "../../store/resetScopes";
import { useStarPickerStore } from "../../store/starPickerStore";
import { resetStores } from "../../store/storeFixture";
import { useToolStore } from "../../store/toolStore";
import { starClassView } from "../../test/builders";
import { drawnBrowseKeys, drawnButton, drawnBy, lastDrawn } from "../../test/drawn";
import { stubPrefs } from "../../test/prefs";
import { GroupTree, type GroupTreeProps } from "../browseDialog/GroupTree";
import { StarPicker } from "./StarPicker";

stubPrefs(new Map());

const VIEWS = [
  starClassView("sc_g", "pc_g_star"),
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
const stars = () => useToolStore.getState().shapeMemory.stars;

beforeEach(() => {
  resetStores();
  useFileSessionStore.setState({
    status: "ready",
    kind: "save",
    capabilities: SAVE_CAPABILITIES,
  });
  useGameDataStore.setState({
    status: "ready",
    starClasses: new Map(VIEWS.map((v) => [v.key, v])),
    names: NAMES,
  });
  useGeneratorStore.setState({
    starClasses: VIEWS.map(({ key }) => ({
      key,
      label: LABELS[key],
      odds: 1,
      randomOdds: 1,
      regular: key === "sc_g",
    })),
  });
  useToolStore.setState({ tool: "shape", pendingShape: null });
  useToolStore.getState().setShapeStars({ kind: "random" });
});

describe("the star picker", () => {
  it("lists every star in groups by star count, a binary named by its stars", () => {
    picker().open("one", null);
    const text = html();
    expect(rows(text)).toEqual(["sc_g", "sc_m", "sc_o", "sc_binary_1"]);
    expect(text).toContain("G Star + M Star");
    expect(text).toMatch(/Binaries<\/span><span class="browse-count">1</);

    picker().setQuery("m star");
    expect(rows(html())).toEqual(["sc_binary_1"]);
    picker().setQuery("sc_o");
    expect(rows(html())).toEqual(["sc_o"]);
  });

  it("gives the shape the highlighted star and closes", () => {
    picker().open("one", "sc_o");
    html();
    drawnButton("Use this star").onClick();
    expect(stars()).toEqual({ kind: "one", class: "sc_o" });
    expect(html()).toBe("");
  });

  it("ticks the mix's stars, and ticks or unticks all it lists", () => {
    useToolStore.getState().setShapeStars({ kind: "mix", classes: ["sc_g"] });
    picker().open("mix", "sc_m");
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
    expect(picker().picking).toBe("mix");
    drawnButton("Done").onClick();
    expect(picker().picking).toBeNull();
  });

  it("lists one group, and closes when the game data is read again", () => {
    picker().open("one", null);
    html();
    const tree = lastDrawn(({ type }) => type === GroupTree, "the groups");
    const { groups, onSelect } = tree as unknown as GroupTreeProps;
    onSelect(groups.find((g) => g.label === "Binaries")!.id);
    expect(rows(html())).toEqual(["sc_binary_1"]);
    // The id holds in any language, so it is not the label.
    expect(picker().group).not.toBe("Binaries");
    for (const reset of GAME_DATA_SCOPED) reset();
    expect(picker().picking).toBeNull();
  });

  it("shows only while a save's shape is being set up", () => {
    picker().open("one", null);
    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    expect(html()).toBe("");
  });
});
