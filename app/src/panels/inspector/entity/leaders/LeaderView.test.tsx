import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";

const art = vi.hoisted(() => ({ missing: "" }));
vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: (key: string) => key === art.missing && key !== "",
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

vi.mock("../../useHoverCard", () => import("../../../../test/hoverCard"));

import type { LeaderClassView } from "../../../../generated/LeaderClassView";
import type { LeaderView } from "../../../../generated/LeaderView";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { pagesSettled, staleAsks } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { countryPartEntry } from "../../../../store/empires/countryParts";
import { leaderEntry, useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { useTraitPickerStore } from "../../../../store/leaders/traitPickerStore";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import {
  gameDataSummary,
  leaderTierView,
  leaderTraitView as trait,
  leaderView,
  name,
} from "../../../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { hover } from "../../../../test/hoverCard";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { flush } from "../../../../test/flush";
import { RadioButtons } from "../../../chrome/tools/RadioButtons";
import { PickerWindows } from "../../../../test/pickerWindows";
import { offeredRows, windowList } from "../../../../test/windowText";
import { until } from "../../../../test/wait";
import { TextField } from "../../../EditField";
import { FilterField } from "../../../parts";
import { HoverCard, HoverCardBody } from "../../HoverCard";
import { Inspector } from "../../Inspector";
import { DrillRow } from "../../parts";

bindStores();

const EMPIRE = countryNode({ name: { key: "Test Empire", literal: true, variables: [] } });
const COUNTRY_PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const leaderClass = (key: string, label: string): LeaderClassView => ({
  key,
  name: label,
  icon: key === "envoy" ? null : `sprite:${key}`,
  background: `sprite:bg_${key}`,
  ruler_background: "sprite:bg_ruler",
  flag_backgrounds: [
    { flag: "legendary_beholder", background: "sprite:bg_beholder" },
    { flag: "legendary_keides", background: "sprite:bg_keides" },
  ],
  source: null,
});
const RESILIENT = trait("resilient", "Resilient", {
  description: "This leader is seldom ill.",
  kind: "veteran",
  classes: ["scientist", "official"],
  effects: [
    {
      heading: "This Leader",
      who: [],
      except: ["nomadic"],
      per_level: false,
      classes: ["scientist", "official"],
      lines: ["+20 Leader Lifespan"],
    },
    {
      heading: "Planet Governor Effects",
      who: [],
      except: [],
      per_level: false,
      classes: ["official"],
      lines: ["+1 Stability"],
    },
    {
      heading: "Council Effects",
      who: ["ruler", "gestalt"],
      except: [],
      per_level: true,
      classes: ["scientist"],
      lines: ["Unity: §G+5%§!"],
    },
    {
      heading: null,
      who: ["ruler"],
      except: [],
      per_level: false,
      classes: ["scientist"],
      lines: ["+1 Envoy"],
    },
  ],
  unlisted: ["scientist"],
});
const TRAITS = [
  RESILIENT,
  trait("resilient_2", "Resilient II", {
    kind: "veteran",
    replaces: [RESILIENT.key],
    opposites: ["leader_trait_stubborn", "leader_trait_stubborn_2"],
    dlcs: ["Galactic Paragons"],
    gain_effect: true,
    unlisted: ["scientist"],
  }),
  trait("stubborn", "Stubborn", { kind: "negative", opposites: [RESILIENT.key] }),
  trait("stubborn_2", "Stubborn II", {
    kind: "negative",
    replaces: ["leader_trait_stubborn"],
  }),
  trait("shipwright", "Shipwright", { classes: ["official"] }),
  trait("gardener", "Gardener", { classes: ["official"], source: "More Traits" }),
  trait("botanist", "Zealous Botanist", { source: "More Traits" }),
];
const GAME_DATA = {
  status: "ready" as const,
  leaderClasses: new Map(
    [
      leaderClass("official", "Official"),
      leaderClass("scientist", "Scientist"),
      leaderClass("envoy", "Envoy"),
    ].map((view) => [view.key, view]),
  ),
  leaderTraits: new Map(TRAITS.map((view) => [view.key, view])),
  leaderTiers: [
    leaderTierView("default", 1, { name: "Common" }),
    leaderTierView("renowned", 2, { color: "#a382ff" }),
  ],
  councilPositions: new Map([
    [
      "councilor_research",
      {
        key: "councilor_research",
        name: "Head of Research",
        icon: "sprite:seat_research",
        source: null,
      },
    ],
  ]),
};

const RULER = leaderView({
  id: 1,
  name: name("HUM1_CHR_Linntyla"),
  class: "official",
  level: 2,
  age: 34,
  ruler: true,
});
const COUNCILLOR = leaderView({
  id: 2,
  tier: "leader_tier_renowned",
  level: 7,
  council_seat: "councilor_research",
  posting: { kind: "ship", id: 31, name: name("HUM1_SHIP_Limpok") },
  traits: ["leader_trait_resilient", "leader_trait_from_a_mod"],
});
const ENVOY = leaderView({
  id: 3,
  name: name("HUM1_CHR_Monnobaki"),
  class: "envoy",
  age: 44,
  posting: { kind: "galactic_community", id: null, name: null },
});
const LEADERS = [RULER, COUNCILLOR, ENVOY];

/** The Inspector with `stack` open on its Overview. */
function draw(): string {
  return drawnBy(() =>
    renderToStaticMarkup(
      <>
        <Inspector />
        <PickerWindows />
      </>,
    ),
  );
}

/** Lands `leaders` as the empire's fresh read, with its page open. */
async function reads(leaders: LeaderView[]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValueOnce(leaders);
  usePageStore.getState().request("leaders", EMPIRE.id);
  await pagesSettled();
}

/** An edit to the empire, after which its leaders read as `leaders`. */
async function rereads(leaders: LeaderView[]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValueOnce(leaders);
  usePageStore
    .getState()
    .noteEdit(editResult({ touched_entities: [{ kind: "country", id: EMPIRE.id }] }));
  await until(() => expect(staleAsks("leaders")).toEqual([]));
}

/** The page of leader `id`, opened from the empire's. */
function pageOf(id: number): string {
  useInspectorStore.setState({
    stack: [COUNTRY_PAGE, leaderEntry(EMPIRE.id, id, "as opened")],
    tab: "overview",
  });
  return draw();
}

function empirePage(): string {
  const leaders = countryPartEntry(EMPIRE.id, "leaders");
  useInspectorStore.setState({ stack: [COUNTRY_PAGE, leaders], tab: "overview" });
  return draw();
}

const numberField = (label: string) => {
  const props = drawnField(TextField, label);
  if (props.kind !== "number") throw new Error("a number field");
  return props;
};
const nameField = () => {
  const props = drawnField(TextField, "Name");
  if (props.kind !== "text") throw new Error("a text field");
  return props;
};
const block = (html: string) => shown(html.slice(html.indexOf("Leaders · ")));
const top = () => useInspectorStore.getState().stack.at(-1)?.ref;

beforeEach(async () => {
  hover.shown = false;
  art.missing = "";
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
  useGameDataStore.setState(GAME_DATA);
});

describe("an empire's Leaders block", () => {
  it("lists them in the order read, each a link with their class, role, traits and level", async () => {
    await reads(LEADERS);
    const text = block(empirePage());

    expect(text).toMatch(
      /^Leaders · 3 Linntyla Official · Ruler Level 2 Haghonon Renowned Scientist · Head of Research/,
    );
    expect(text).toContain("Level 7");
    expect(text).toContain("▸ Envoys 1");
    expect(text).not.toContain("Monnobaki");

    const row = lastDrawn((el) => el.type === DrillRow, "a leader's row") as { onOpen(): void };
    row.onOpen();
    expect(top()).toEqual({ kind: "leader", country: EMPIRE.id, id: COUNCILLOR.id });
  });

  it("shows 5 and a button for the rest, and a filter from 10", async () => {
    const many = (n: number) =>
      Array.from({ length: n }, (_, i) => leaderView({ id: 100 + i, level: 50 - i }));
    await reads(many(9));
    const html = empirePage();
    expect(html.match(/class="ins-leader-level"/g)).toHaveLength(5);
    expect(html).toContain("Show 4 more");
    expect(() => lastDrawn((el) => el.type === FilterField, "the filter")).toThrow();

    usePageStore.getState().clear();
    await reads(many(10));
    empirePage();
    lastDrawn((el) => el.type === FilterField, "the filter");
  });

  it("is absent for an empire with none, where the save takes no new ones", async () => {
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, leader_roster: false },
    });
    await reads([]);
    useInspectorStore.setState({ stack: [COUNTRY_PAGE], tab: "overview" });
    expect(draw()).not.toContain("Leaders");
  });
});

describe("a leader's page", () => {
  it("heads with a card, then the fields, the traits and what they are", async () => {
    await reads(LEADERS);
    const html = pageOf(COUNCILLOR.id);

    const text = shown(html);
    expect(text).toContain("Haghonon #2 Renowned Scientist Head of Research");
    expect(text).toMatch(
      /Traits Resilient ✕ From a mod ✕ \+ Add trait… About Class Scientist Posting Ship.* Hired 2200\.01\.01/,
    );
    expect(text).not.toContain("Empire Test Empire ›");
    for (const key of ["bg_scientist", "seat_research"]) expect(html).toContain(`sprite:${key}`);
    expect(html).toContain('class="rank-mark" style="--rank:#a382ff"');
    expect(html).toContain('src="sprite:rank#2"');
    expect(numberField("Level").value).toBe(7);
    expect(numberField("Age").value).toBe(43);
    expect(html).not.toContain("trait pick");
    expect(html).not.toContain("The highest level");

    expect(pageOf(RULER.id)).toContain("sprite:bg_ruler");
    expect(shown(draw())).not.toContain("Common");
    expect(shown(draw())).toContain("No traits");
  });

  it("sends one op for each field, and none for the value it shows", async () => {
    await reads(LEADERS);
    const offer = ["leader_trait_shipwright"];
    mockedIpc.leaderLevelOp.mockImplementation(async (_country, leader, level) => {
      return { type: "SetLeaderLevel", leader, level, offer };
    });
    pageOf(COUNCILLOR.id);
    nameField().onCommit("Haghonon ");
    numberField("Level").onCommit(7);
    numberField("Level").onCommit(2.5);
    numberField("Age").onCommit(-1);

    nameField().onCommit(" Ada ");
    numberField("Level").onCommit(12);
    numberField("Age").onCommit(60);
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(3));
    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "RenameLeader", leader: 2, name: "Ada" },
      { type: "SetLeaderLevel", leader: 2, level: 12, offer },
      { type: "SetLeaderAge", leader: 2, age: 60 },
    ]);
    expect(mockedIpc.leaderLevelOp.mock.calls).toEqual([[EMPIRE.id, 2, 12]]);
  });

  it("says how many trait picks wait, and that a raise brings none where it can't", async () => {
    const without = /Raising the level now won't give trait picks/;
    await reads([
      { ...COUNCILLOR, trait_picks: 4 },
      { ...RULER, trait_picks: 1 },
      leaderView({ id: 9 }),
    ]);
    expect(shown(pageOf(COUNCILLOR.id))).toContain("4 trait picks are waiting in the game.");
    expect(shown(pageOf(RULER.id))).toContain("1 trait pick is waiting in the game.");
    expect(shown(pageOf(9))).not.toMatch(without);
    useGameDataStore.setState({ status: "idle" });
    expect(shown(pageOf(9))).toMatch(without);
    expect(shown(pageOf(RULER.id))).not.toMatch(without);
  });

  it("says so when a raise brought no trait picks, until the level changes again", async () => {
    const without = /Raising the level now won't give trait picks/;
    await reads([COUNCILLOR]);
    mockedIpc.leaderLevelOp.mockImplementation(async (_country, leader, level) => {
      return { type: "SetLeaderLevel", leader, level };
    });
    mockedIpc.applyOp.mockResolvedValue(editResult());
    const raise = async (level: number, after: Partial<LeaderView>) => {
      pageOf(COUNCILLOR.id);
      const before = mockedIpc.applyOp.mock.calls.length;
      numberField("Level").onCommit(level);
      await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(before + 1));
      await flush();
      await rereads([{ ...COUNCILLOR, level, ...after }]);
      return shown(pageOf(COUNCILLOR.id));
    };
    expect(await raise(8, {})).toMatch(without);
    expect(await raise(5, {})).not.toMatch(without);
    const some = await raise(6, { trait_picks: 1 });
    expect(some).toContain("1 trait pick is waiting");
    expect(some).not.toMatch(without);
    expect(await raise(12, {})).not.toMatch(without);
  });

  it("puts a legendary leader before the first background their flags bring, ruler or not", async () => {
    const flags = ["renowned", "legendary_keides", "legendary_beholder"];
    await reads([
      { ...RULER, flags },
      { ...COUNCILLOR, flags: flags.slice(0, 2) },
    ]);
    const ruler = pageOf(RULER.id);
    expect(ruler).toContain("sprite:bg_beholder");
    expect(ruler).not.toContain("sprite:bg_ruler");
    expect(pageOf(COUNCILLOR.id)).toContain("sprite:bg_keides");
  });

  it("shows their portrait on the card, and says when Stellaris may show another face", async () => {
    const [own, picked] = ["portrait:human_female_05:attach1", "portrait:human_male_02:tex3"];
    await reads([
      { ...RULER, face: { key: own, exact: true } },
      { ...COUNCILLOR, face: { key: picked, exact: false } },
      ENVOY,
    ]);
    const varies = "Stellaris picks this leader&#x27;s face, so it may look different there.";
    const ruler = pageOf(RULER.id);
    expect(ruler).toContain(`src="${own}"`);
    expect(ruler).not.toContain(varies);
    const councillor = pageOf(COUNCILLOR.id);
    expect(councillor).toContain(`<span class="page-head-portrait" title="${varies}">`);
    expect(councillor).toContain(`src="${picked}"`);
    expect(pageOf(ENVOY.id)).not.toContain("pictured");

    art.missing = picked;
    expect(pageOf(COUNCILLOR.id)).not.toContain("pictured");
  });

  it("reads the leaders again once game data that can draw them has loaded", async () => {
    await reads(LEADERS);
    pageOf(RULER.id);
    const face = { key: "portrait:human", exact: true };
    mockedIpc.getLeaders.mockResolvedValueOnce([{ ...RULER, face }]);
    useGameDataStore.setState({ version: useGameDataStore.getState().version + 1 });
    await until(() => expect(staleAsks("leaders")).toEqual([]));
    expect(draw()).toContain('src="portrait:human"');
  });

  it("locks the name alone in a save whose leaders can't be renamed", async () => {
    await reads([{ ...COUNCILLOR, renamable: false }]);
    pageOf(COUNCILLOR.id);
    expect(nameField().disabledReason).toMatch(/can't be renamed in a save from this version/);
    expect(numberField("Level").disabledReason).toBeUndefined();
    expect(numberField("Age").disabledReason).toBeUndefined();

    await rereads([COUNCILLOR]);
    pageOf(COUNCILLOR.id);
    expect(nameField().disabledReason).toBeUndefined();
  });

  it("says what the highest level is past it", async () => {
    await reads([leaderView({ id: 2, level: 11 }), leaderView({ id: 9, level: 16 })]);
    expect(shown(pageOf(2))).toContain("The highest level in Stellaris is 10.");

    // A mod's cap, as the game data gives it.
    useGameDataStore.setState({ summary: gameDataSummary({ top_leader_level: 15 }) });
    expect(shown(pageOf(2))).not.toContain("The highest level");
    expect(shown(pageOf(9))).toContain("The highest level in Stellaris is 15.");
  });

  it("gives an envoy a name and an age to edit, and their level and empire as text", async () => {
    await reads(LEADERS);
    const text = shown(pageOf(ENVOY.id));
    expect(nameField().value).toBe("Monnobaki");
    expect(numberField("Age").value).toBe(44);
    expect(() => numberField("Level")).toThrow();
    expect(text).toContain("Class Envoy Level 1 Posting Galactic Community Empire Test Empire ›");
    expect(() => drawnButton("Dismiss")).toThrow();
    expect(text).not.toContain("Traits");
    expect(text).not.toContain("Add trait");
    expect(text).not.toContain("trait pick");
  });

  it("reads without game data, with no icons", async () => {
    useGameDataStore.setState({ ...useGameDataStore.getInitialState() });
    await reads([{ ...COUNCILLOR, hired: null, tier: null }]);
    const html = pageOf(COUNCILLOR.id);
    expect(html).not.toContain("<img");
    const text = shown(html);
    expect(text).toContain("Haghonon #2 Scientist Councilor research");
    expect(text).toMatch(/Traits Resilient ✕ From a mod ✕ \+ Add trait… About Class Scientist/);
    expect(drawnButton("Remove Resilient").disabled).toBeUndefined();
    expect(drawnButton("+ Add trait…")).toMatchObject({
      disabled: true,
      title: "Adding a trait needs the game data",
    });
    expect(text).not.toContain("Hired");
    expect(block(empirePage())).toContain("Haghonon Scientist · Councilor research · Ship Level 7");
  });

  it("describes a trait in the hover card, by its kind, what it does for their class and the game's text", async () => {
    await reads(LEADERS);
    hover.shown = true;
    pageOf(COUNCILLOR.id);
    expect(lastDrawn((el) => el.type === HoverCard, "the trait's card").item).toMatchObject({
      label: "Resilient",
      category: "Veteran trait",
      sections: [
        {
          heading: "This Leader · Except for nomadic empires",
          lines: ["+20 Leader Lifespan"],
        },
        {
          heading: "Council Effects · As ruler · For gestalt empires · For each leader level",
          lines: ["Unity: §G+5%§!"],
        },
        { heading: "As ruler", lines: ["+1 Envoy"] },
      ],
      note: "Has other effects that depend on the empire or the game.",
      description: "This leader is seldom ill.",
    });
  });
});

describe("a leader's traits", () => {
  const LACKING = "leader_trait_from_a_mod";
  /** The councillor's page with the trait picker open, once its rows are read. */
  async function openPicker(): Promise<string> {
    pageOf(COUNCILLOR.id);
    drawnButton("+ Add trait…").onClick();
    await until(() => expect(useTraitPickerStore.getState().choices.kind).toBe("ready"));
    return draw();
  }

  it("are taken off by the button on each, one the game data doesn't define too", async () => {
    await reads(LEADERS);
    pageOf(COUNCILLOR.id);
    drawnButton("Remove Resilient").onClick();
    drawnButton("Remove From a mod").onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(2));
    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "RemoveLeaderTrait", leader: 2, trait: RESILIENT.key },
      { type: "RemoveLeaderTrait", leader: 2, trait: LACKING },
    ]);
  });

  it("are offered by class, then by mod, without those they have, and say what matters", async () => {
    await reads(LEADERS);
    const html = await openPicker();
    expect(offeredRows(html)).toEqual([
      "Resilient II",
      "Stubborn",
      "Shipwright",
      "Zealous Botanist",
      "Gardener",
    ]);
    const text = windowList(html);
    expect(text).toMatch(/Scientist traits Resilient II /);
    expect(text).toMatch(/Stubborn Excludes Resilient Levels 1 to 2 /);
    expect(text).toMatch(/Other classes Shipwright Official /);
    expect(text).toMatch(/More Traits Zealous Botanist .*Add Gardener Official /);
    expect(html).not.toContain("No effect");
    expect(lastDrawn((el) => el.type === HoverCardBody, "the first row's card").item).toMatchObject(
      {
        label: "Resilient II",
        category: "Veteran trait",
        warn: [
          "Replaces Resilient",
          "Excludes Stubborn",
          "The game offers it only with Galactic Paragons",
        ],
        note:
          "Has other effects that depend on the empire or the game.\n" +
          "Adding it here skips what the game does when a leader gains this trait.",
      },
    );

    useTraitPickerStore.getState().setChip("negative");
    expect(offeredRows(draw())).toEqual(["Stubborn"]);
  });

  it("gain a tier in place of the lower one, and the picker stays open", async () => {
    await reads(LEADERS);
    await openPicker();
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    drawnButton("Add Resilient II").onClick();
    await until(() => expect(useTraitPickerStore.getState().added).toBe("Added Resilient II"));
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddLeaderTrait",
      leader: 2,
      trait: "leader_trait_resilient_2",
      replaces: [RESILIENT.key],
    });
    await rereads([{ ...COUNCILLOR, traits: ["leader_trait_resilient_2"] }]);
    expect(offeredRows(draw())).not.toContain("Resilient");
  });

  it("add the level picked on the right, whose row then says so", async () => {
    await reads(LEADERS);
    await openPicker();
    const { setLevel } = useTraitPickerStore.getState();
    setLevel("leader_trait_stubborn", "leader_trait_stubborn_2");
    useTraitPickerStore.getState().setQuery("stubborn");
    draw();
    const levels = lastDrawn((el) => el.type === RadioButtons, "the levels");
    expect(levels).toMatchObject({
      value: "leader_trait_stubborn_2",
      choices: [{ label: "Level 1" }, { label: "Level 2" }],
    });
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    drawnButton("Add Stubborn II").onClick();
    await until(() => expect(useTraitPickerStore.getState().added).toBe("Added Stubborn II"));
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
      expect.objectContaining({ type: "AddLeaderTrait", trait: "leader_trait_stubborn_2" }),
    );

    const { target, open } = useTraitPickerStore.getState();
    void open({ ...target!, leader: { ...COUNCILLOR, traits: ["leader_trait_stubborn_2"] } });
    expect(draw()).toMatch(
      /aria-label="Add Stubborn II" disabled="" title="This leader already has it"/,
    );
    setLevel("leader_trait_stubborn", "leader_trait_stubborn");
    expect(draw()).toContain("This leader already has a higher level of it");
  });

  it("can't be changed in a save from before Stellaris 4.0", async () => {
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, leader_traits: false },
    });
    await reads(LEADERS);
    const html = pageOf(COUNCILLOR.id);
    expect(shown(html)).toMatch(/Traits Resilient From a mod About/);
    expect(html).not.toContain("Remove Resilient");
    expect(html).not.toContain("Add trait");
  });
});

describe("the breadcrumb of a leader's page", () => {
  it("names them as they now stand and steps through the list, envoys last", async () => {
    await reads(LEADERS);
    expect(pageOf(RULER.id)).toContain('<span class="here">Linntyla</span>');
    expect(drawnButton("Previous leader")).toMatchObject({ "aria-disabled": true });

    drawnButton("Next leader").onClick();
    draw();
    drawnButton("Next leader").onClick();
    draw();
    drawnButton("Next leader").onClick();
    expect(draw()).toContain('<span class="here">Monnobaki</span>');
    expect(drawnButton("Next leader")).toMatchObject({ "aria-disabled": true });
    expect(drawnButton("Next leader").disabled).toBeUndefined();
    expect(useInspectorStore.getState().stack).toHaveLength(2);

    expect(empirePage()).not.toContain("Next leader");
  });

  it("keeps the order the page was opened in when an edit moves them, without those gone since", async () => {
    const [first, second, third, fourth] = [9, 8, 7, 6].map((level, i) =>
      leaderView({ id: 11 + i, name: name(`HUM1_CHR_Leader${i}`), level }),
    );
    await reads([first, second, third, fourth]);
    empirePage();
    const row = lastDrawn((el) => el.type === DrillRow, "the last row") as { onOpen(): void };
    row.onOpen();
    draw();
    drawnButton("Previous leader").onClick();
    draw();
    drawnButton("Previous leader").onClick();
    expect(top()).toMatchObject({ id: second.id });

    await rereads([first, fourth, { ...second, level: 1 }]);
    draw();
    drawnButton("Next leader").onClick();
    expect(top()).toMatchObject({ id: fourth.id });
  });
});

describe("a leader's page under another", () => {
  it("is named as an undo leaves it, though only the page on top is drawn", async () => {
    await reads(LEADERS);
    useInspectorStore.setState({
      stack: [
        COUNTRY_PAGE,
        leaderEntry(EMPIRE.id, 2, "Ada"),
        {
          ref: { kind: "nodelist", parent: { kind: "leader", id: 2 }, path: ["name"], of: null },
          label: "Name block",
        },
      ],
      tab: "data",
    });
    await rereads([{ ...COUNCILLOR, name: { key: "Undone", literal: true, variables: [] } }]);
    expect(draw()).toContain(">Undone</button>");
  });
});

describe("a leader who is gone", () => {
  it("closes their page once an undo's fresh read comes without them", async () => {
    await reads(LEADERS);
    pageOf(COUNCILLOR.id);
    mockedIpc.undo.mockResolvedValue(
      editResult({ touched_entities: [{ kind: "country", id: EMPIRE.id }] }),
    );
    mockedIpc.getLeaders.mockResolvedValueOnce([RULER]);
    await useEditorStore.getState().undo();
    await until(() => expect(staleAsks("leaders")).toEqual([]));
    expect(useInspectorStore.getState().stack).toEqual([COUNTRY_PAGE]);
  });

  it("closes it for another document's empire without them, and stays for one with them", async () => {
    await reads(LEADERS);
    pageOf(COUNCILLOR.id);
    await openWith(OPEN_RESULT, { path: "other.sav", galaxy: { countries: [EMPIRE] } });
    useInspectorStore.setState({
      stack: [COUNTRY_PAGE, leaderEntry(EMPIRE.id, COUNCILLOR.id, "Haghonon")],
    });
    expect(shown(draw())).toContain("Reading the leader…");
    await reads([RULER, COUNCILLOR]);
    expect(top()?.kind).toBe("leader");

    usePageStore.getState().clear();
    await reads([RULER]);
    expect(useInspectorStore.getState().stack).toEqual([COUNTRY_PAGE]);
  });
});
