import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, editResult, OPEN_RESULT } from "../../../store/fixture";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { EntityAddr } from "../../../generated/EntityAddr";
import type { LeaderCandidates } from "../../../generated/LeaderCandidates";
import type { LeaderClassView } from "../../../generated/LeaderClassView";
import type { LeaderView } from "../../../generated/LeaderView";
import type { NewLeader } from "../../../generated/NewLeader";
import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { bindStores } from "../../../store/bindStores";
import { useEditorStore } from "../../../store/editorStore";
import { useEntityStore } from "../../../store/entityStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { leaderEntry, useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useLeaderPickerStore } from "../../../store/leaderPickerStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { detail, leaderView, name } from "../../../test/builders";
import { drawnBy, drawnButton, drawnField } from "../../../test/drawn";
import { shown } from "../../../test/elements";
import { flush } from "../../../test/flush";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { ComboField } from "../../ComboField";
import { Inspector } from "../Inspector";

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

/** The leaders each country has in the save, and the candidates of the home empire. */
let save: { leaders: Map<number, LeaderView[]>; pool: LeaderView[] };

function draw(): string {
  return drawnBy(() => renderToStaticMarkup(<Inspector />));
}
const stack = () => useInspectorStore.getState().stack;
const settled = () => until(() => expect(useEntityStore.getState().pending.size).toBe(0));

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
  draw();
  useEntityStore.getState().requestLeaders(HOME.id);
  await settled();
  return draw();
}

async function pageOf(leader: LeaderView, under: Entry[] = [HOME_PAGE]): Promise<string> {
  await homePage();
  useInspectorStore.setState({ stack: [...under, leaderEntry(HOME.id, leader.id, "as opened")] });
  return draw();
}

async function openPicker(): Promise<string> {
  await homePage();
  drawnButton("+ Add leader…").onClick();
  await until(() => expect(useLeaderPickerStore.getState().choices).not.toBeNull());
  return draw();
}

beforeEach(async () => {
  resetStores();
  armSession();
  save = { leaders: new Map([[HOME.id, [RULER, ADA]]]), pool: [CANDIDATE] };
  mockedIpc.getLeaders.mockImplementation(async (id) => save.leaders.get(id) ?? []);
  mockedIpc.getLeaderCandidates.mockImplementation(async () => ({
    leaders: save.pool,
    rolled: save.pool.length === 0 ? null : "2200.01.01",
  }));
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
    const text = shown(html);
    expect(text).toMatch(
      /New leader · 2 Commander Add Scientist Add Candidates · 1 Oskel Commander · Level 2 · age 38 · Warlike Hire/,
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

    await until(() => expect(useLeaderPickerStore.getState().choices?.list).toEqual([]));
    const text = shown(draw());
    expect(text).toContain("This empire has no candidates.");
    expect(text).toContain("✓ Hired Oskel");
    expect(text).toContain("New leader · 2");
  });

  it("doesn't say there are no candidates when they couldn't be read", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    mockedIpc.getLeaderCandidates.mockRejectedValueOnce(new Error("unreadable"));
    const text = shown(await openPicker());
    expect(text).not.toContain("no candidates");
    expect(text).toContain("New leader · 2");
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
    expect(shown(draw()), "the old list stays up").toContain("Candidates · 2");
    drawnButton("Hire Ibsen").onClick();
    await flush();
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    expect(mockedIpc.rollNewLeader).not.toHaveBeenCalled();

    land({ leaders: [next], rolled: null });
    await until(() => expect(useLeaderPickerStore.getState().choices?.list).toEqual([next]));
    await flush();
    draw();
    drawnButton("Hire Ibsen").onClick();
    await until(() => expect(useLeaderPickerStore.getState().added).toBe("Hired Ibsen"));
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

  it("adds a rolled leader of a class and opens their page", async () => {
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
    await until(() =>
      expect(stack().at(-1)?.ref).toEqual({ kind: "leader", country: HOME.id, id: 30 }),
    );
    await settled();
    expect(mockedIpc.rollNewLeader).toHaveBeenCalledWith(HOME.id, "scientist", expect.any(Number));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddLeader",
      country: HOME.id,
      leader: rolled,
    });
    expect(shown(draw())).toContain("Bea #30");
    expect(useLeaderPickerStore.getState().target).toBeNull();

    mockedIpc.undo.mockImplementationOnce(
      edited(has([RULER, ADA], []), [HOMES, { kind: "leader", id: 30 }]),
    );
    await useEditorStore.getState().undo();
    await until(() => expect(stack()).toEqual([HOME_PAGE]));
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
        expect(useEntityStore.getState().staleLeaders.size).toBe(0);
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
    expect(mockedIpc.confirm.mock.calls[0][0]).toBe("Dismiss Ada from Home Empire?");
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
    mockedIpc.confirm.mockResolvedValueOnce(false);
    drawnButton("Dismiss").onClick();
    await until(() => expect(mockedIpc.confirm).toHaveBeenCalled());
    expect(mockedIpc.confirm.mock.calls[0][0]).toBe(
      "Dismiss Linntyla, the ruler of Home Empire? The heir takes over, or Stellaris makes a new ruler.",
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
