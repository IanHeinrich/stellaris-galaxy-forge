import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../store/fixture";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: (keys: string[]) => keys[0] }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

vi.mock("../useHoverCard", () => import("../../../test/hoverCard"));

import type { LeaderClassView } from "../../../generated/LeaderClassView";
import type { LeaderTraitView } from "../../../generated/LeaderTraitView";
import type { LeaderView } from "../../../generated/LeaderView";
import { bindStores } from "../../../store/bindStores";
import { useEditorStore } from "../../../store/editorStore";
import { useEntityStore } from "../../../store/entityStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { leaderEntry, useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { leaderView, name } from "../../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../../test/drawn";
import { shown } from "../../../test/elements";
import { hover } from "../../../test/hoverCard";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { TextField } from "../../EditField";
import { FilterField } from "../../parts";
import { HoverCard } from "../HoverCard";
import { Inspector } from "../Inspector";
import { DrillRow } from "../parts";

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
const RESILIENT: LeaderTraitView = {
  key: "leader_trait_resilient",
  name: "Resilient",
  description: "This leader is seldom ill.",
  classes: ["scientist"],
  kind: "veteran",
  tier: null,
  replaces: [],
  icon: "leader_trait:leader_trait_resilient",
  source: null,
};
const GAME_DATA = {
  status: "ready" as const,
  leaderClasses: new Map(
    [
      leaderClass("official", "Official"),
      leaderClass("scientist", "Scientist"),
      leaderClass("envoy", "Envoy"),
    ].map((view) => [view.key, view]),
  ),
  leaderTraits: new Map([[RESILIENT.key, RESILIENT]]),
  leaderTiers: [
    { key: "leader_tier_default", name: "Common", tier: 1, bar: "leader_tier:none" },
    { key: "leader_tier_renowned", name: "Renowned Paragon", tier: 2, bar: "leader_tier:renowned" },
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
  return drawnBy(() => renderToStaticMarkup(<Inspector />));
}

/** Lands `leaders` as the empire's fresh read, with its page open. */
async function reads(leaders: LeaderView[]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValueOnce(leaders);
  useEntityStore.getState().requestLeaders(EMPIRE.id);
  await until(() => expect(useEntityStore.getState().pending.size).toBe(0));
}

/** An edit to the empire, after which its leaders read as `leaders`. */
async function rereads(leaders: LeaderView[]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValueOnce(leaders);
  useEntityStore.getState().invalidate([{ kind: "country", id: EMPIRE.id }]);
  await until(() => expect(useEntityStore.getState().staleLeaders.size).toBe(0));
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
  useInspectorStore.setState({ stack: [COUNTRY_PAGE], tab: "overview" });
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
const block = (html: string) =>
  shown(html.slice(html.indexOf('aria-label="Leaders'), html.indexOf('aria-label="Flag"')));
const top = () => useInspectorStore.getState().stack.at(-1)?.ref;

beforeEach(async () => {
  hover.shown = false;
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
  useGameDataStore.setState(GAME_DATA);
});

describe("an empire's Leaders block", () => {
  it("lists them in the order read, each a link with their role, level and age", async () => {
    await reads(LEADERS);
    const text = block(empirePage());

    expect(text).toMatch(
      /^.*Leaders · 3 Linntyla Ruler Level 2 · age 34 Haghonon Head of Research/,
    );
    expect(text).toContain("Level 7 · age 43");
    expect(text).toContain("▸ Envoys 1");
    expect(text).not.toContain("Monnobaki");

    const row = lastDrawn((el) => el.type === DrillRow, "a leader's row") as { onOpen(): void };
    row.onOpen();
    expect(top()).toEqual({ kind: "leader", country: EMPIRE.id, id: COUNCILLOR.id });
  });

  it("shows 8 and a button for the rest, and a filter past 20", async () => {
    const many = (n: number) =>
      Array.from({ length: n }, (_, i) => leaderView({ id: 100 + i, level: 50 - i }));
    await reads(many(20));
    const html = empirePage();
    expect(html.match(/class="ins-leader-level"/g)).toHaveLength(8);
    expect(html).toContain("show 12 more");
    expect(() => lastDrawn((el) => el.type === FilterField, "the filter")).toThrow();

    useEntityStore.getState().clear();
    await reads(many(21));
    empirePage();
    lastDrawn((el) => el.type === FilterField, "the filter");
  });

  it("is absent for an empire with none", async () => {
    await reads([]);
    expect(empirePage()).not.toContain("Leaders");
  });
});

describe("a leader's page", () => {
  it("heads with a card, then the fields, the traits and what they are", async () => {
    await reads(LEADERS);
    const html = pageOf(COUNCILLOR.id);

    const text = shown(html);
    expect(text).toContain("Haghonon #2 Renowned Paragon Scientist Head of Research");
    expect(text).toMatch(/Traits Resilient From a mod About Class Scientist Posting Ship/);
    expect(text).toContain("Empire Test Empire › Hired 2200.01.01");
    for (const key of ["bg_scientist", "seat_research"]) expect(html).toContain(`sprite:${key}`);
    expect(html).toContain('src="leader_tier:renowned"');
    expect(numberField("Level").value).toBe(7);
    expect(numberField("Age").value).toBe(43);
    expect(html).toContain("doesn&#x27;t give trait picks");
    expect(html).not.toContain("The highest level");

    expect(pageOf(RULER.id)).toContain("sprite:bg_ruler");
    expect(shown(draw())).not.toContain("Common");
    expect(shown(draw())).toContain("No traits");
  });

  it("sends one op for each field, and none for the value it shows", async () => {
    await reads(LEADERS);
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
      { type: "SetLeaderLevel", leader: 2, level: 12 },
      { type: "SetLeaderAge", leader: 2, age: 60 },
    ]);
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
    await reads([leaderView({ id: 2, level: 11 })]);
    expect(shown(pageOf(2))).toContain("The highest level in Stellaris is 10.");
  });

  it("gives an envoy a name and an age to edit, and their level as text", async () => {
    await reads(LEADERS);
    const text = shown(pageOf(ENVOY.id));
    expect(nameField().value).toBe("Monnobaki");
    expect(numberField("Age").value).toBe(44);
    expect(() => numberField("Level")).toThrow();
    expect(text).toContain("Class Envoy Level 1 Posting Galactic Community");
    expect(text).not.toContain("Traits");
    expect(text).not.toContain("trait picks");
  });

  it("reads without game data, with no icons", async () => {
    useGameDataStore.setState({ ...useGameDataStore.getInitialState() });
    await reads([{ ...COUNCILLOR, hired: null, tier: null }]);
    const html = pageOf(COUNCILLOR.id);
    expect(html).not.toContain("<img");
    const text = shown(html);
    expect(text).toContain("Haghonon #2 Scientist Councilor research");
    expect(text).toContain("Traits Resilient From a mod About Class Scientist Posting Ship Empire");
    expect(text).not.toContain("Hired");
    expect(block(empirePage())).toContain("Haghonon Councilor research · Ship Level 7 · age 43");
  });

  it("describes a trait in the hover card, by its kind and the game's text", async () => {
    await reads(LEADERS);
    hover.shown = true;
    pageOf(COUNCILLOR.id);
    expect(lastDrawn((el) => el.type === HoverCard, "the trait's card").item).toMatchObject({
      label: "Resilient",
      category: "Veteran trait",
      description: "This leader is seldom ill.",
    });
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
    await until(() => expect(useEntityStore.getState().staleLeaders.size).toBe(0));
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

    useEntityStore.getState().clear();
    await reads([RULER]);
    expect(useInspectorStore.getState().stack).toEqual([COUNTRY_PAGE]);
  });
});
