import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { EntityAddr } from "../../../../generated/EntityAddr";
import type { LeaderCandidates } from "../../../../generated/LeaderCandidates";
import type { LeaderClassView } from "../../../../generated/LeaderClassView";
import type { LeaderView } from "../../../../generated/LeaderView";
import type { NewLeader } from "../../../../generated/NewLeader";
import type { NewParagon } from "../../../../generated/NewParagon";
import type { ParagonChoice } from "../../../../generated/ParagonChoice";
import type { ParagonState } from "../../../../generated/ParagonState";
import type { ParagonVersion } from "../../../../generated/ParagonVersion";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { pagesSettled, staleAsks } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useLeadersStore } from "../../../../store/leaders/leadersStore";
import { LeadersWindow } from "../../../leaders/LeadersWindow";
import { leaderEntry, useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { useLeaderPickerStore } from "../../../../store/leaders/leaderPickerStore";
import { useOpCheckStore } from "../../../../store/app/opCheckStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { PickerWindows } from "../../../../test/pickerWindows";
import { windowList } from "../../../../test/windowText";
import { detail, leaderView, name } from "../../../../test/builders";
import { drawnBy, drawnButton, drawnField } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { flush } from "../../../../test/flush";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { ComboField } from "../../../ComboField";
import { Inspector } from "../../Inspector";
import { failed, ready } from "../../../../lib/read";
import { askedTexts, questions } from "../../../../test/questions";

bindStores();

const country = (id: number, label: string, country_type = "default") =>
  countryNode({ id, name: name(label), name_key: label, country_type });
const HOME = country(1, "Home Empire");
const AWAY = country(2, "Away Empire");
const COUNTRIES = [
  HOME,
  AWAY,
  country(3, "Cave Painters", "primitive"),
  country(4, "Tiyanki", "tiyanki"),
];
const HOME_PAGE: Entry = { ref: { kind: "country", id: HOME.id }, label: "Home Empire" };

const leaderClass = (key: string, label: string): LeaderClassView => ({
  key,
  name: label,
  icon: `sprite:${key}`,
  background: null,
  ruler_background: null,
  flag_backgrounds: [],
  source: null,
});
const RULER = leaderView({
  id: 10,
  name: name("HUM1_CHR_Linntyla"),
  class: "official",
  ruler: true,
});
const ADA = leaderView({ id: 11, name: name("HUM1_CHR_Ada") });
const CANDIDATE = leaderView({
  id: 20,
  name: name("HUM1_CHR_Oskel"),
  class: "commander",
  level: 2,
  age: 38,
  traits: ["leader_trait_warlike"],
  face: { key: "portrait:human_1", exact: false },
});

/** The leaders each country has in the save, the candidates of the home empire, and the paragons. */
let save: { leaders: Map<number, LeaderView[]>; pool: LeaderView[]; paragons: ParagonChoice[] };

function draw(): string {
  return drawnBy(() =>
    renderToStaticMarkup(
      <>
        <Inspector />
        <LeadersWindow />
        <PickerWindows />
      </>,
    ),
  );
}
const stack = () => useInspectorStore.getState().stack;
const settled = () => pagesSettled();

/** An edit, undo or redo that leaves the save as `after` says, having touched `touched`. */
function edited(after: () => void, touched: EntityAddr[]) {
  return async () => {
    after();
    return editResult({ touched_entities: touched });
  };
}
const HOMES: EntityAddr = { kind: "country", id: HOME.id };
const AWAYS: EntityAddr = { kind: "country", id: AWAY.id };
const adas: EntityAddr = { kind: "leader", id: ADA.id };
const has = (home: LeaderView[], away: LeaderView[]) => () =>
  (save.leaders = new Map([
    [HOME.id, home],
    [AWAY.id, away],
  ]));

async function homePage(): Promise<string> {
  useInspectorStore.setState({ stack: [HOME_PAGE], tab: "overview" });
  useLeadersStore.getState().open(HOME.id);
  draw();
  usePageStore.getState().request("leaders", HOME.id);
  await settled();
  return draw();
}

async function pageOf(leader: LeaderView, under: Entry[] = [HOME_PAGE]): Promise<string> {
  await homePage();
  useLeadersStore.getState().close();
  useInspectorStore.setState({ stack: [...under, leaderEntry(HOME.id, leader.id, "as opened")] });
  return draw();
}

async function openPicker(): Promise<string> {
  await homePage();
  drawnButton("+ Add leader…").onClick();
  await until(() => expect(useLeaderPickerStore.getState().choices.kind).not.toBe("waiting"));
  return draw();
}

beforeEach(async () => {
  resetStores();
  armSession();
  save = { leaders: new Map([[HOME.id, [RULER, ADA]]]), pool: [CANDIDATE], paragons: [] };
  mockedIpc.getLeaders.mockImplementation(async (id) => save.leaders.get(id) ?? []);
  mockedIpc.getLeaderCandidates.mockImplementation(async () => ({
    leaders: save.pool,
    rolled: save.pool.length === 0 ? null : "2200.01.01",
  }));
  mockedIpc.getParagons.mockImplementation(async () => save.paragons);
  await openWith(OPEN_RESULT, { galaxy: { countries: COUNTRIES } });
  useGameDataStore.setState({
    status: "ready",
    leaderClasses: new Map(
      [
        leaderClass("scientist", "Scientist"),
        leaderClass("commander", "Commander"),
        leaderClass("envoy", "Envoy"),
      ].map((view) => [view.key, view]),
    ),
  });
});

describe("the Add leader picker", () => {
  it("lists a new leader of each class but envoys, then the candidates, and narrows both by class", async () => {
    const html = await openPicker();
    const text = windowList(html);
    expect(text).toMatch(
      /New leader Commander Add Scientist Add Candidates Oskel Commander · Level 2 · age 38 Hire/,
    );
    expect(html).toContain("portrait:human_1");

    useLeaderPickerStore.getState().setChip("scientist");
    expect(shown(draw())).not.toContain("Oskel");
    expect(() => drawnButton("Add Commander")).toThrow();
    drawnButton("Add Scientist");
  });

  it("hires a candidate and reads the pool again, saying when none is left", async () => {
    await openPicker();
    mockedIpc.applyOp.mockImplementationOnce(
      edited(() => (save.pool = []), [HOMES, { kind: "leader", id: CANDIDATE.id }]),
    );
    drawnButton("Hire Oskel").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Hired Oskel"));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "RecruitLeader", leader: 20 });

    await until(() => expect(useLeaderPickerStore.getState().choices).toEqual(ready([])));
    const text = shown(draw());
    expect(text).toContain("This empire has no candidates.");
    expect(text).toContain("✓ Hired Oskel");
    expect(text).toContain("New leader Commander Add Scientist Add");
  });

  it("doesn't say there are no candidates when they couldn't be read", async () => {
    mockedIpc.getLeaderCandidates.mockRejectedValueOnce(new Error("unreadable"));
    const text = shown(await openPicker());
    expect(text).toContain("Couldn't read this list: unreadable Try again");
    expect(text).not.toContain("no candidates");
    expect(text).toContain("New leader Commander Add Scientist Add");
  });

  it("takes one add at a time, until the candidates it left are read", async () => {
    const next = leaderView({ id: 21, name: name("HUM1_CHR_Ibsen"), class: "commander" });
    save.pool = [CANDIDATE, next];
    await openPicker();
    let land!: (pool: LeaderCandidates) => void;
    mockedIpc.getLeaderCandidates.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    mockedIpc.applyOp.mockImplementation(edited(() => undefined, [HOMES]));

    drawnButton("Hire Oskel").onClick();
    drawnButton("Hire Oskel").onClick();
    drawnButton("Add Scientist").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Hired Oskel"));
    expect(shown(draw()), "the old list stays up").toContain(
      "Candidates Oskel Commander · Level 2 · age 38 Hire Ibsen",
    );
    drawnButton("Hire Ibsen").onClick();
    await flush();
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    expect(mockedIpc.rollNewLeader).not.toHaveBeenCalled();

    land({ leaders: [next], rolled: null });
    await until(() => expect(useLeaderPickerStore.getState().choices).toEqual(ready([next])));
    await flush();
    draw();
    drawnButton("Hire Ibsen").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Added 2: Oskel, Ibsen"));
  });

  it("takes another add after one that was refused", async () => {
    await openPicker();
    mockedIpc.applyOp.mockRejectedValueOnce(new Error("refused"));
    drawnButton("Hire Oskel").onClick();
    await until(() => expect(useFileSessionStore.getState().error).not.toBeNull());
    await flush();
    mockedIpc.applyOp.mockImplementationOnce(edited(() => (save.pool = []), [HOMES]));
    drawnButton("Hire Oskel").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Hired Oskel"));
  });

  it("adds a rolled leader of a class and stays open", async () => {
    const rolled: NewLeader = {
      class: "scientist",
      species: 1,
      portrait: "human",
      name: name("HUM1_CHR_Bea"),
      age: 31,
      level: 1,
    };
    const bea = leaderView({ id: 30, name: rolled.name, age: 31 });
    mockedIpc.rollNewLeader.mockResolvedValueOnce(rolled);
    await openPicker();
    mockedIpc.applyOp.mockImplementationOnce(
      edited(has([RULER, ADA, bea], []), [HOMES, { kind: "leader", id: 30 }]),
    );
    drawnButton("Add Scientist").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Added Scientist"));
    await settled();
    expect(mockedIpc.rollNewLeader).toHaveBeenCalledWith(HOME.id, "scientist", expect.any(Number));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddLeader",
      country: HOME.id,
      leader: rolled,
    });
    usePageStore.getState().request("leaders", HOME.id);
    await settled();
    expect(shown(draw())).toContain("1 Bea No posting");
    expect(stack()).toEqual([HOME_PAGE]);
    expect(useLeaderPickerStore.getState().target).not.toBeNull();
  });

  it("shows why a leader wasn't added, and stays open", async () => {
    await openPicker();
    mockedIpc.rollNewLeader.mockResolvedValueOnce(null);
    drawnButton("Add Scientist").onClick();
    await until(() =>
      expect(useFileSessionStore.getState().error).toBe("This empire takes no leaders"),
    );
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(useLeaderPickerStore.getState().target).not.toBeNull();
  });
});

describe("the paragons in the Add leader picker", () => {
  const ABSENT: ParagonState = { kind: "absent" };
  const paragon = (label: string, over: Partial<NewParagon> = {}): NewParagon => ({
    class: "scientist",
    tier: "leader_tier_renowned",
    portrait: "face",
    name: name(label),
    age: 61,
    level: 4,
    traits: ["leader_trait_warlike"],
    species: { kind: "new", class: "HUM" },
    immortal: false,
    event_leader: false,
    hide_age: false,
    ...over,
  });
  type Added = Extract<ParagonVersion["offer"], { kind: "add" }>;
  const offered = (made: NewParagon, over: Partial<Added> = {}): Added => ({
    kind: "add",
    paragon: made,
    story: "none",
    minds_ethics: false,
    left_out: [],
    does_more: false,
    rolls_traits: false,
    ...over,
  });
  const choice = (
    label: string,
    offer: ParagonVersion["offer"],
    state: ParagonState = ABSENT,
    over: Partial<ParagonChoice> = {},
  ): ParagonChoice => ({
    key: `NAME_${label}`,
    name: label,
    source: null,
    version: {
      class: offer.kind === "add" ? offer.paragon.class : "commander",
      tier: "leader_tier_renowned",
      portrait: "face",
      description: `${label}'s story.`,
      catch_phrase: null,
      hints: { flags: [] },
      offer,
    },
    face: `portrait:${label}`,
    state,
    ...over,
  });
  const alive = (
    country: number,
    id: number,
    label: string,
    leaves_story = false,
  ): ParagonState => ({
    kind: "alive",
    country,
    leaves_story,
    leader: leaderView({ id, name: name(label), level: 7, age: 90 }),
  });
  const SHIP = { kind: "refused", reason: "ship" } as const;
  /** The Paragons group of the open picker, as text. */
  const group = () => windowList(draw()).split("Paragons ")[1];
  const paragonsRead = () =>
    until(() => expect(useLeaderPickerStore.getState().paragons).toEqual(ready(save.paragons)));

  async function openOn(...paragons: ParagonChoice[]): Promise<void> {
    save.paragons = paragons;
    await openPicker();
    await paragonsRead();
    draw();
  }

  it("lists those the empire can take by name, then its own, then those that can't be added", async () => {
    await openOn(
      choice("Azaryn", SHIP),
      choice("Bemat", offered(paragon("Bemat")), alive(HOME.id, 40, "Bemat")),
      choice("Zulyn", offered(paragon("Zulyn", { hide_age: true })), { kind: "gone" }),
      choice("Keides", SHIP, alive(AWAY.id, 41, "Keides")),
      choice("Hox", offered(paragon("Hox"))),
    );
    expect(group()).toMatch(
      new RegExp(
        [
          "^Hox Scientist · Level 4 · age 61 Add",
          "Keides Scientist · Level 7 · age 90 Serves Away Empire Move here",
          "Zulyn Scientist · Level 4 They died or left, and can be added again Add",
          "Bemat Scientist · Level 7 · age 90 Already in this empire",
          "Azaryn Commander Can't be added: comes with a ship of their own",
        ].join(" "),
      ),
    );
    expect(() => drawnButton("Add Bemat")).toThrow();
    expect(() => drawnButton("Add Azaryn")).toThrow();
    const html = draw();
    expect(html).toContain("portrait:Hox");
    expect(html.match(/dp-row off/g)).toHaveLength(1);

    useLeaderPickerStore.getState().setChip("commander");
    expect(group()).toMatch(/^Azaryn/);
    useLeaderPickerStore.getState().setQuery("hox");
    useLeaderPickerStore.getState().setChip("All");
    expect(group()).toMatch(/^Hox/);
    useLeaderPickerStore.getState().setQuery("warlike");
    expect(group()).toMatch(/^Hox .* Zulyn/);
    useLeaderPickerStore.getState().setQuery("");
    useLeaderPickerStore.getState().setChip("Paragons");
    expect(group()).toMatch(/^Hox/);
    expect(shown(draw())).not.toContain("New leader");
  });

  it("gives someone of two classes a row for each, and says what an add can't bring", async () => {
    await openOn(
      choice(
        "Sidni",
        offered(paragon("Sidni", { class: "commander" }), {
          minds_ethics: true,
          left_out: ["paint_it"],
          does_more: true,
        }),
      ),
      choice("Sidni", offered(paragon("Sidni")), ABSENT, { source: "More Paragons" }),
    );
    const text = group();
    expect(text).toMatch(/^Sidni .*Commander · Level 4.* Sidni Scientist · Level 4/);
    expect(text).toContain("May lose heart or leave if the empire's ethics change");
    expect(text).toContain("Hiring them in the game does more than adding them here");
    expect(text).not.toContain("paint_it");

    useLeaderPickerStore.getState().setQuery("sidni");
    useLeaderPickerStore.getState().setChip("scientist");
    const card = shown(draw());
    expect(card).toContain("More Paragons");
    expect(card).toContain("Sidni's story.");
  });

  it("warns on the row of one whose story an add doesn't start", async () => {
    const seralune = paragon("Seralune", { country_flags: ["sgf_visited"] });
    await openOn(
      choice(
        "Seralune",
        offered(seralune, {
          story: "not_started",
          left_out: ["set_country_flag hired_nomadic_princess"],
        }),
      ),
      choice("Hox", offered(paragon("Hox"))),
      choice(
        "Keides",
        offered(paragon("Keides"), {
          story: "not_started",
          left_out: ["change_background_ethic ethic_pacifist behind a condition"],
          does_more: true,
          rolls_traits: true,
        }),
      ),
    );
    const text = group();
    expect(text).toMatch(
      /^Hox Scientist · Level 4 · age 61 Add Keides .* Seralune Scientist · Level 4 · age 61 Their story won't start Add/,
    );
    expect(text).toMatch(
      /Keides Scientist · Level 4 · age 61 Their story won't start.*Joins without the traits the game would roll for them.*Hiring them in the game does more than adding them here Add/,
    );
    drawnButton("Add Seralune").onClick();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenCalledWith({
        type: "AddParagon",
        country: HOME.id,
        paragon: seralune,
      }),
    );
  });

  it("tells before the add what the story it starts brings", async () => {
    await openOn(
      choice("Sero", offered(paragon("Sero"), { story: "sero" })),
      choice("Seralune", offered(paragon("Seralune"), { story: "seralune" })),
    );
    expect(mockedIpc.getParagons).toHaveBeenLastCalledWith(HOME.id);
    const text = group();
    expect(text).toMatch(
      /Seralune Scientist · Level 4 · age 61 Her story starts about two years into play The game won't let you dismiss her until it ends Add/,
    );
    expect(text).toMatch(
      /Sero Scientist · Level 4 · age 61 Pre-sapients appear on the capital a day into play Add/,
    );
    expect(text).not.toContain("won't start");
  });

  it("adds one and stays open, then has them as the empire's own until undone", async () => {
    const hox = choice("Hox", offered(paragon("Hox")));
    await openOn(hox);
    const joined = leaderView({ id: 50, name: name("Hox") });
    const touched: EntityAddr[] = [HOMES, { kind: "leader", id: 50 }];
    mockedIpc.applyOp.mockImplementationOnce(
      edited(() => {
        has([RULER, ADA, joined], [])();
        save.paragons = [{ ...hox, state: alive(HOME.id, 50, "Hox") }];
      }, touched),
    );
    drawnButton("Add Hox").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Added Hox"));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddParagon",
      country: HOME.id,
      paragon: paragon("Hox"),
    });
    expect(stack()).toEqual([HOME_PAGE]);

    await paragonsRead();
    expect(group()).toMatch(/^Hox Scientist · Level 7 · age 90 Already in this empire/);
    expect(() => drawnButton("Add Hox")).toThrow();

    mockedIpc.undo.mockImplementationOnce(
      edited(() => {
        has([RULER, ADA], [])();
        save.paragons = [hox];
      }, touched),
    );
    await useEditorStore.getState().undo();
    await settled();
    const { target, open } = useLeaderPickerStore.getState();
    // The page hands the open picker a target with the new count, from an effect no test runs.
    open({ ...target!, edits: useOpCheckStore.getState().edits });
    await paragonsRead();
    expect(group()).toMatch(/^Hox Scientist .* Add/);
  });

  it("moves one over from another empire and stays open", async () => {
    const keides = choice("Keides", SHIP, alive(AWAY.id, 41, "Keides"));
    await openOn(keides);
    const moved = leaderView({ id: 41, name: name("Keides") });
    mockedIpc.applyOp.mockImplementationOnce(
      edited(has([RULER, ADA, moved], []), [HOMES, AWAYS, { kind: "leader", id: 41 }]),
    );
    drawnButton("Move Keides here").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Moved Keides here"));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "SetLeaderEmpire",
      leader: 41,
      country: HOME.id,
    });
  });

  it("warns before a move that ends the story of one it waits for", async () => {
    await openOn(
      choice("Seralune", SHIP, alive(AWAY.id, 41, "Seralune", true)),
      choice("Sero", SHIP, alive(AWAY.id, 42, "Sero")),
    );
    const [seralune, sero] = group().split("Move here");
    expect(seralune).toContain("Their story won't start");
    expect(sero).not.toContain("won't start");
  });

  it("leaves the group out with none to list, and says why when they couldn't be read", async () => {
    await openOn();
    expect(shown(draw())).not.toContain("Paragons");

    useLeaderPickerStore.getState().reset();
    mockedIpc.getParagons.mockRejectedValueOnce(new Error("unreadable"));
    await openPicker();
    await until(() =>
      expect(useLeaderPickerStore.getState().paragons).toEqual(failed("unreadable")),
    );
    const text = shown(draw());
    expect(text).toContain("Couldn't read this list: unreadable Try again");
    expect(text).not.toContain("Paragons");
    expect(text).toContain("Candidates Oskel");
  });
});

describe("a leader's Empire field", () => {
  const field = () => drawnField(ComboField, "Empire");

  it("offers every other country the Empires tab lists", async () => {
    await pageOf(ADA);
    expect(field().value).toBe("Home Empire");
    expect(field().items.map((item) => item.label)).toEqual(["Away Empire", "Cave Painters"]);
  });

  it("moves them, and their page follows through undo and redo", async () => {
    await pageOf(ADA);
    const moved = edited(has([RULER], [ADA]), [HOMES, AWAYS, adas]);
    const back = edited(has([RULER, ADA], []), [HOMES, AWAYS, adas]);
    const on = (id: number) =>
      until(() => {
        expect(stack()).toHaveLength(2);
        expect(stack()[1].ref).toEqual({ kind: "leader", country: id, id: ADA.id });
        expect(staleAsks("leaders")).toEqual([]);
      });

    mockedIpc.applyOp.mockImplementationOnce(moved);
    field().onPick(String(AWAY.id));
    await on(AWAY.id);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "SetLeaderEmpire",
      leader: ADA.id,
      country: AWAY.id,
    });
    draw();
    expect(field().value).toBe("Away Empire");

    mockedIpc.undo.mockImplementationOnce(back);
    await useEditorStore.getState().undo();
    await on(HOME.id);
    mockedIpc.redo.mockImplementationOnce(moved);
    await useEditorStore.getState().redo();
    await on(AWAY.id);
  });

  it("is disabled with the core's reason", async () => {
    mockedIpc.checkOp.mockResolvedValue(detail("no empire has them as a leader"));
    await pageOf(ADA);
    await until(() => {
      draw();
      expect(field().disabledReason).toBe("no empire has them as a leader");
    });
    expect(drawnButton("Dismiss").disabled).toBe(true);
  });
});

describe("Dismiss", () => {
  /** The page of `leader`, once the core has said they can go. */
  async function dismissable(leader: LeaderView, under?: Entry[]): Promise<void> {
    await pageOf(leader, under);
    await until(() => {
      draw();
      expect(drawnButton("Dismiss").disabled).toBe(false);
    });
  }

  it("asks, then ends on their empire's page", async () => {
    await dismissable(ADA);
    mockedIpc.applyOp.mockImplementationOnce(edited(has([RULER], []), [HOMES, adas]));
    drawnButton("Dismiss").onClick();
    await until(() => expect(stack()).toEqual([HOME_PAGE]));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "RemoveLeader", leader: ADA.id });
    expect(askedTexts()[0]).toBe("Dismiss Ada from Home Empire?");
  });

  it("opens the empire's page when they were reached from another", async () => {
    const other: Entry = { ref: { kind: "country", id: AWAY.id }, label: "Away Empire" };
    await dismissable(ADA, [other]);
    mockedIpc.applyOp.mockImplementationOnce(edited(has([RULER], []), [HOMES, adas]));
    drawnButton("Dismiss").onClick();
    await until(() => expect(stack()).toEqual([other, HOME_PAGE]));
  });

  it("says who follows a ruler, and does nothing when declined", async () => {
    await dismissable(RULER);
    questions.mockReturnValueOnce(null);
    drawnButton("Dismiss").onClick();
    await until(() => expect(questions).toHaveBeenCalled());
    expect(askedTexts()[0]).toBe(
      "Dismiss Linntyla, the ruler of Home Empire? The heir takes over, or the game makes a new ruler.",
    );
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(stack()).toHaveLength(2);
  });
});

it("leaves all three out of a save that can't take them", async () => {
  useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, leader_roster: false } });
  expect(await homePage()).not.toContain("Add leader");
  const html = await pageOf(ADA);
  expect(html).not.toContain("Dismiss");
  expect(() => drawnField(ComboField, "Empire")).toThrow();
});
