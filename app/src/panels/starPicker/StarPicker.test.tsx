import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/systemAddEdits", { spy: true });
vi.mock("../useNewSystemPreview", { spy: true });

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import { addRandomSystemAt } from "../../store/editor/systemAddEdits";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { GAME_DATA_SCOPED } from "../../store/resetScopes";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { useStarPickerStore, type StarOffer } from "../../store/pickers/starPickerStore";
import { OPEN_RESULT } from "../../store/fixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { useToolStore } from "../../store/toolStore";
import { pickSummary, regularStarView, starClassView } from "../../test/builders";
import { drawnBrowseKeys, drawnButton, drawnBy, lastDrawn } from "../../test/drawn";
import { stubPrefs } from "../../test/prefs";
import { openWith } from "../../test/session";
import { GroupTree, type GroupTreeProps } from "../browseDialog/GroupTree";
import { useNewSystemPreview } from "../useNewSystemPreview";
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
    drawnButton("Use this star").onClick();
    expect(onPick).toHaveBeenCalledExactlyOnceWith("sc_o");
    expect(html()).toBe("");
  });

  it("lists only the classes or the star bodies it is offered", () => {
    openOne({ kind: "classes", keys: ["sc_o", "sc_g"] });
    expect(rows(html())).toEqual(["sc_g", "sc_o"]);
    openOne({ kind: "types", keys: ["pc_o_star", "pc_black_hole", "pc_g_star"] });
    expect(rows(html())).toEqual(["pc_g_star", "pc_o_star", "pc_black_hole"]);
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

  it("adds a system around the star at the right-clicked point", async () => {
    armSession();
    await openWith(OPEN_RESULT);
    load();
    vi.mocked(addRandomSystemAt).mockReset().mockResolvedValue(true);
    picker().open({ kind: "add", at: { x: -50, y: -20 }, anchor: { x: 400, y: 300 } }, "sc_o");
    expect(html()).toContain("New system at -50.00, -20.00");
    drawnButton("Place").onClick();
    expect(addRandomSystemAt).toHaveBeenCalledExactlyOnceWith(-50, -20, "sc_o");
  });

  it("shows on the map the star the list shows highlighted, and no star for none", async () => {
    armSession();
    await openWith(OPEN_RESULT);
    load();
    const shown = () => {
      html();
      return vi.mocked(useNewSystemPreview).mock.lastCall?.[0]?.places[0].star_class;
    };
    picker().open({ kind: "add", at: { x: -50, y: -20 }, anchor: { x: 400, y: 300 } }, "sc_o");
    expect(shown()).toBe("sc_o");
    picker().setQuery("nothing like it");
    expect(shown()).toBeNull();
    expect(drawnButton("Place").disabled).toBe(true);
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
    expect(drawnButton("Use this star").disabled).toBe(false);
    expect(mockedIpc.getAddSystemPicks).toHaveBeenCalledOnce();
    await until(() => expect(useGeneratorStore.getState().picks.kind).not.toBe("waiting"));

    const { rolledStarClasses } = useGameDataStore.getState();
    const left = valueOf(rolledStarClasses)!.filter(({ key }) => key !== "sc_binary_1");
    useGameDataStore.setState({ rolledStarClasses: ready(left) });
    picker().setGroup(null);
    expect(rows(html())).toEqual(["sc_g", "sc_m", "sc_o"]);
    expect(drawnButton("Use this star").disabled).toBe(true);
  });

  it("closes once there is no game data to list stars from", () => {
    openOne(ROLLED, "sc_g");
    useGameDataStore.setState({ status: "error" });
    for (const reset of GAME_DATA_SCOPED) reset();
    expect(picker().picking).toBeNull();
  });
});
