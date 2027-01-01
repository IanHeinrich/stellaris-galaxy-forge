import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("../../useHoverCard", () => import("../../../../test/hoverCard"));

import type { EmpireKind } from "../../../../generated/EmpireKind";
import type { ParagonChoice } from "../../../../generated/ParagonChoice";
import type { TraitEffectsView } from "../../../../generated/TraitEffectsView";
import { bindStores } from "../../../../store/bindStores";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { lastAnswer, usePageStore } from "../../../../store/pages/pageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useLeadersStore } from "../../../../store/leaders/leadersStore";
import { LeadersWindow } from "../../../leaders/LeadersWindow";
import { leaderEntry, useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { useLeaderPickerStore } from "../../../../store/leaders/leaderPickerStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { useTraitPickerStore } from "../../../../store/leaders/traitPickerStore";
import { PickerWindows } from "../../../../test/pickerWindows";
import { governmentView, leaderTraitView, leaderView, name } from "../../../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { hover } from "../../../../test/hoverCard";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { HoverCard, HoverCardBody, type CardItem } from "../../HoverCard";
import { Inspector } from "../../Inspector";
import type { PickerPart } from "../picker/PickerMenu";
import { ready } from "../../../../lib/read";

bindStores();

const effects = (lines: string[], over: Partial<TraitEffectsView> = {}): TraitEffectsView => ({
  heading: "Council Effects",
  who: [],
  except: [],
  per_level: false,
  classes: ["scientist"],
  lines,
  ...over,
});
const THRIFTY = leaderTraitView("thrifty", "Thrifty", {
  effects: [
    effects(["+1 Trade"], { except: ["gestalt"] }),
    effects(["+1 Energy"], { who: ["gestalt"] }),
    effects(["+2 Energy"], { who: ["ruler", "gestalt"], per_level: true }),
  ],
  per_empire: [
    { empires: ["regular", "nomadic"], effects: [effects(["+1 Trade"])], unlisted: [] },
    {
      empires: ["hive_mind", "machine_intelligence"],
      effects: [
        effects(["+1 Energy"], { except: ["ruler"] }),
        effects(["+2 Energy"], { who: ["ruler"], per_level: true }),
      ],
      unlisted: [],
    },
    { empires: ["individual_machine"], effects: [], unlisted: [] },
    { empires: ["wilderness"], effects: [], unlisted: ["scientist"] },
  ],
});
const HOME = countryNode({ name: name("Home Empire") });
const HIVE = countryNode({
  id: HOME.id + 1,
  name: name("Hive Empire"),
  name_key: "Hive Empire",
});
const HOME_PAGE: Entry = { ref: { kind: "country", id: HOME.id }, label: "Home Empire" };
const ADA = leaderView({ id: 2, traits: [THRIFTY.key] });
const EVERY_KIND = [
  { heading: "Council Effects · Except for gestalt empires", lines: ["+1 Trade"] },
  { heading: "Council Effects · For gestalt empires", lines: ["+1 Energy"] },
  {
    heading: "Council Effects · As ruler · For gestalt empires · For each leader level",
    lines: ["+2 Energy"],
  },
];
const REGULAR = [{ heading: "Council Effects", lines: ["+1 Trade"] }];

const draw = () =>
  drawnBy(() =>
    renderToStaticMarkup(
      <>
        <Inspector />
        <LeadersWindow />
        <PickerWindows />
      </>,
    ),
  );
const settled = () => pagesSettled();

/** Opens `stack` in an empire of `kind`, whose leaders are `leaders`. */
async function open(stack: Entry[], kind: EmpireKind | null, leaders = [ADA]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValue(leaders);
  mockedIpc.getGovernment.mockImplementation(async (id) => ({
    ...governmentView(),
    kind: id === HIVE.id ? "hive_mind" : kind,
  }));
  usePageStore.getState().request("leaders", HOME.id);
  usePageStore.getState().request("government", HOME.id);
  await settled();
  useInspectorStore.setState({ stack, tab: "overview" });
  draw();
}
/** The card of the only trait icon in the open leader picker. */
function pickedCard(): CardItem {
  const row = lastDrawn(
    ({ props }) => (props.item as { parts?: PickerPart[] } | undefined)?.parts?.length === 1,
    "a row with one trait",
  );
  return (row.item as { parts: PickerPart[] }).parts[0].card;
}
const lastCard = () =>
  lastDrawn((el) => el.type === HoverCard, "the trait's card").item as CardItem;

async function pageCard(kind: EmpireKind | null): Promise<CardItem> {
  hover.shown = true;
  await open([HOME_PAGE, leaderEntry(HOME.id, ADA.id, "Ada")], kind);
  return lastCard();
}

beforeEach(async () => {
  hover.shown = false;
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { countries: [HOME, HIVE] } });
  useGameDataStore.setState({
    status: "ready",
    leaderTraits: new Map([[THRIFTY.key, THRIFTY]]),
  });
});

describe("a trait's card", () => {
  it("lists what holds in the leader's kind of empire, without naming it", async () => {
    const card = await pageCard("regular");
    expect(card.sections).toEqual(REGULAR);
    expect(card.note).toBeUndefined();
  });

  it("keeps the ruler's own version and what each level brings", async () => {
    expect((await pageCard("hive_mind")).sections).toEqual([
      { heading: "Council Effects · Except as ruler", lines: ["+1 Energy"] },
      { heading: "Council Effects · As ruler · For each leader level", lines: ["+2 Energy"] },
    ]);
  });

  it("lists every kind's under its heading where the empire's can't be told", async () => {
    expect((await pageCard(null)).sections).toEqual(EVERY_KIND);
  });

  it("lists what every kind has where the empire's has nothing of its own", async () => {
    expect((await pageCard("nomadic_hive_mind")).sections).toEqual(EVERY_KIND);
  });

  it("says so where it does nothing for the empire's kind", async () => {
    const none = await pageCard("individual_machine");
    expect(none.sections).toEqual([]);
    expect(none.note).toBe("Has effects only for other kinds of empire.");
  });

  it("says only that more depends on the empire where something was left out", async () => {
    const more = await pageCard("wilderness");
    expect(more.sections).toEqual([]);
    expect(more.note).toBe("Has other effects that depend on the empire or the game.");
  });

  it("goes by the leader's empire in the trait picker", async () => {
    const stack = [HOME_PAGE, leaderEntry(HOME.id, ADA.id, "Ada")];
    await open(stack, "regular", [{ ...ADA, traits: [] }]);
    drawnButton("+ Add trait…").onClick();
    await until(() => expect(useTraitPickerStore.getState().choices.kind).toBe("ready"));
    draw();
    const { item } = lastDrawn((el) => el.type === HoverCardBody, "the row's card");
    expect(item).toMatchObject({ label: "Thrifty", sections: REGULAR });
  });

  it("goes by the empire a leader would join in the leader picker", async () => {
    mockedIpc.getLeaderCandidates.mockResolvedValue({ leaders: [ADA], rolled: null });
    mockedIpc.getParagons.mockResolvedValue([]);
    useLeadersStore.getState().open(HOME.id);
    await open([HOME_PAGE], "regular", []);
    drawnButton("+ Add leader…").onClick();
    await until(() => expect(useLeaderPickerStore.getState().choices.kind).toBe("ready"));
    draw();
    expect(pickedCard().sections).toEqual(REGULAR);
  });

  it("goes by the joining empire for a paragon who serves another kind", async () => {
    const serving: ParagonChoice = {
      key: "NAME_Hox",
      name: "Hox",
      source: null,
      version: {
        class: "scientist",
        tier: "leader_tier_renowned",
        portrait: null,
        description: null,
        catch_phrase: null,
        hints: { flags: [] },
        offer: { kind: "refused", reason: "ship" },
      },
      face: null,
      state: { kind: "alive", country: HIVE.id, leaves_story: false, leader: ADA },
    };
    mockedIpc.getLeaderCandidates.mockResolvedValue({ leaders: [], rolled: null });
    mockedIpc.getParagons.mockResolvedValue([serving]);
    useLeadersStore.getState().open(HOME.id);
    await open([HOME_PAGE], "regular", []);
    usePageStore.getState().request("government", HIVE.id);
    await settled();
    expect(lastAnswer(usePageStore.getState().held, "government", HIVE.id)?.kind).toBe("hive_mind");
    drawnButton("+ Add leader…").onClick();
    await until(() => expect(useLeaderPickerStore.getState().paragons).toEqual(ready([serving])));
    expect(shown(draw())).toContain("Serves Hive Empire");
    expect(pickedCard().sections).toEqual(REGULAR);
  });
});
