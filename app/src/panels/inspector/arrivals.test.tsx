import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));

import type { DepositTypeView } from "../../generated/DepositTypeView";
import type { EditResult } from "../../generated/EditResult";
import { DETAILS_DEBOUNCE_MS } from "../../store/batching";
import { bindStores } from "../../store/bindStores";
import { runOp } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { depositTypeView, editResult, planetPage } from "../../store/fixture";
import { useInspectorStore } from "../../store/inspectorStore";
import { useLeaderPickerStore } from "../../store/leaders/leaderPickerStore";
import { leaderView, name } from "../../test/builders";
import type { LeaderPick, LeaderPickRow } from "../../lib/leaders/leaderRoster";
import { LeadersBlock } from "./entity/leaders/LeadersBlock";
import { useSceneStore } from "../../store/sceneStore";
import { hookHost, scrolledTo } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { later } from "../../test/wait";
import { landPage, render } from "./entity/bodies/bodyPageFixture";
import { details, land, open, overview, planet, resetStores, SYSTEM } from "./inspectorFixture";
import { BodySelectionView } from "./selection/BodySelectionView";

bindStores();

const [WORLD, OTHER] = [100, 101];
const OP = { type: "AddDeposit", body: WORLD, kind: "d_blocker_9" } as const;

const TOUCHED: Partial<EditResult> = { touched_entities: [{ kind: "planet", id: WORLD }] };

const blocker = (key: string) => depositTypeView(key, { name: `Name of ${key}`, blocker: true });
const blockers = (n: number) => Array.from({ length: n }, (_, i) => `d_blocker_${i + 1}`);
const world = (kinds: readonly string[]) =>
  planetPage({ id: WORLD, deposits: kinds.map((kind, id) => ({ id, kind, swap_type: null })) });

/** What `html` lists, a row an edit added in brackets. */
function listed(html: string): string {
  return [
    ...html.matchAll(
      /(<span hidden=""><\/span>)?<div class="pl-dep[^"]*">.*?(?:Name of )?(d_blocker_\d+)|Show \d+ more(?:, \d+ blockers?)?/g,
    ),
  ]
    .map(([all, added, key]) => (key === undefined ? all : added ? `[${key}]` : key))
    .join(" ")
    .replace(/d_blocker_/g, "");
}

const PAGES: [string, () => Promise<() => string>][] = [
  ["a planet's page", async () => () => render(WORLD)],
  [
    "the page of several selected bodies",
    async () => {
      await landPage(planetPage({ id: OTHER }));
      useSceneStore.getState().enterSystem(SYSTEM);
      useSceneStore.getState().selectBody(SYSTEM, WORLD);
      useSceneStore.getState().toggleBody(SYSTEM, OTHER);
      const entry = { ref: { kind: "bodies", system: SYSTEM }, label: "2" } as const;
      return () => renderToStaticMarkup(<BodySelectionView entry={entry} />);
    },
  ],
];

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  await open("save");
});

describe.each(PAGES)("%s", (_, opened) => {
  /** Opens the page on a world with `held`, and draws it until everything it asks for has landed. */
  async function drawn(held: readonly string[]) {
    await landPage(world(held));
    const host = hookHost(await opened());
    const settle = async () => {
      for (let i = 0; i < 4; i++) {
        host.render();
        await vi.advanceTimersByTimeAsync(0);
      }
      return listed(host.render());
    };
    return settle;
  }

  it("shows an added blocker where it ends up once its type has been read", async () => {
    mockedIpc.getDepositTypes.mockImplementation(async (keys) => keys.map(blocker));
    const settle = await drawn(blockers(8));
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8");

    const type = later<DepositTypeView[]>();
    mockedIpc.getDepositTypes.mockReturnValue(type.promise);
    mockedIpc.getPlanetPage.mockResolvedValue(world(blockers(9)));
    mockedIpc.applyOp.mockResolvedValue(editResult(TOUCHED));
    await runOp(OP);
    expect(await settle()).toEqual("[9] 1 2 3 4 5 6 7 Show 1 more, 1 blocker");
    type.land([blocker("d_blocker_9")]);
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 [9]");
  });

  it("shows a row again that an edit adds another copy to, and goes on after an undo", async () => {
    mockedIpc.getDepositTypes.mockImplementation(async (keys) => keys.map(blocker));
    const settle = await drawn(blockers(9));
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 Show 1 more, 1 blocker");

    mockedIpc.getPlanetPage.mockResolvedValue(world([...blockers(9), "d_blocker_9"]));
    mockedIpc.applyOp.mockImplementation(async () => editResult(TOUCHED));
    await runOp(OP);
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 [9]");
    expect(scrolledTo).toHaveBeenCalledTimes(1);

    const three = [...blockers(9), "d_blocker_9", "d_blocker_9"];
    mockedIpc.getPlanetPage.mockResolvedValue(world(three));
    await runOp(OP);
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 [9]");
    expect(scrolledTo).toHaveBeenCalledTimes(2);

    mockedIpc.getPlanetPage.mockResolvedValue(world(blockers(8)));
    mockedIpc.undo.mockResolvedValue(editResult({ ...TOUCHED, history: { undo: [], redo: [] } }));
    await useEditorStore.getState().undo();
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8");
  });

  it("counts no blocker as added when its type is read without an edit", async () => {
    const types = later<DepositTypeView[]>();
    mockedIpc.getDepositTypes.mockReturnValue(types.promise);
    const settle = await drawn(blockers(9));
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 Show 1 more");
    types.land(blockers(9).map(blocker));
    expect(await settle()).toEqual("1 2 3 4 5 6 7 8 Show 1 more, 1 blocker");
  });
});

it("a leader added or moved from the window over the page shows on it and comes into view", async () => {
  const EMPIRE = 1;
  const leader = (id: number) => leaderView({ id, name: name(`Leader ${id}`) });
  let held = Array.from({ length: 7 }, (_, i) => leader(i + 1));
  mockedIpc.getLeaders.mockImplementation(async () => held);
  mockedIpc.getLeaderCandidates.mockResolvedValue({ leaders: [], rolled: null });
  mockedIpc.getParagons.mockResolvedValue([]);
  mockedIpc.rollNewLeader.mockResolvedValue({
    class: "scientist",
    species: 1,
    portrait: "human",
    name: name("Leader 8"),
    age: 31,
    level: 1,
  });
  useInspectorStore.setState({
    stack: [{ ref: { kind: "country", id: EMPIRE }, label: "" }],
    tab: "overview",
  });
  const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
  const settle = async () => {
    for (let i = 0; i < 4; i++) {
      host.render();
      await vi.advanceTimersByTimeAsync(0);
    }
    const rows = /(<span hidden=""><\/span>)|title="[^"]*Leader (\d+)"|Show \d+ more/g;
    return [...host.render().matchAll(rows)]
      .map(([all, mark, id]) => (mark ? "+" : (id ?? all)))
      .join(" ")
      .replace(/\+ (\d+)/g, "[$1]");
  };
  expect(await settle()).toBe("1 2 3 4 5 Show 2 more");

  const { open, add } = useLeaderPickerStore.getState();
  void open({ key: `leaders:${EMPIRE}`, country: EMPIRE, edits: 0 });
  await settle();
  const pick = async (id: number, what: unknown) => {
    mockedIpc.applyOp.mockImplementationOnce(async () => {
      held = [...held, leader(id)];
      return editResult({
        touched_entities: [
          { kind: "country", id: EMPIRE },
          { kind: "leader", id },
        ],
      });
    });
    void add({ label: `Leader ${id}`, pick: what as LeaderPick } as LeaderPickRow);
  };
  scrolledTo.mockClear();
  await pick(8, { kind: "new", view: { key: "scientist" } });
  expect(await settle()).toBe("1 2 3 4 5 [8] Show 2 more");
  expect(scrolledTo).toHaveBeenCalledTimes(1);

  await pick(9, { kind: "paragon", act: { kind: "move", leader: leader(9) } });
  expect(await settle()).toBe("1 2 3 4 5 [8] [9] Show 2 more");
  expect(scrolledTo).toHaveBeenCalledTimes(2);
  expect(useLeaderPickerStore.getState().target, "the window stays open").not.toBeNull();
  expect(useInspectorStore.getState().stack).toHaveLength(1);
});

it("a system's bodies are a list started afresh once an edit gives it others", async () => {
  await open("scenario");
  useInspectorStore.setState({ stack: [{ ref: { kind: "system", id: SYSTEM }, label: "" }] });
  const bodies = (n: number) =>
    details({ planets: Array.from({ length: n }, (_, i) => planet(i + 1, `Body_${i + 1}_`)) });
  await land(bodies(14));
  const host = hookHost(overview);
  const settle = async () => {
    for (let i = 0; i < 4; i++) {
      host.render();
      await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
    }
    return [...host.render().matchAll(/Body (\d+)<|Show \d+ more/g)].map((m) => m[1] ?? m[0]);
  };
  expect(await settle()).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "Show 6 more"]);

  mockedIpc.getSystemDetails.mockResolvedValue([bodies(24)]);
  const landed = { details_stale: [SYSTEM], reclassifies: true };
  mockedIpc.applyOp.mockResolvedValue(editResult(landed));
  await runOp({ type: "SetInitializer", system: SYSTEM, initializer: "sol_system_initializer" });
  expect(await settle()).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "Show 16 more"]);

  const { entry } = editResult();
  const undone = { ...landed, history: { undo: [], redo: [entry] } };
  mockedIpc.undo.mockResolvedValue(editResult(undone));
  mockedIpc.getSystemDetails.mockResolvedValue([bodies(14)]);
  await useEditorStore.getState().undo();
  expect(await settle()).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "Show 6 more"]);
  mockedIpc.redo.mockResolvedValue(editResult(landed));
  mockedIpc.getSystemDetails.mockResolvedValue([bodies(24)]);
  await useEditorStore.getState().redo();
  expect(await settle()).toEqual(["1", "2", "3", "4", "5", "6", "7", "8", "Show 16 more"]);
});
