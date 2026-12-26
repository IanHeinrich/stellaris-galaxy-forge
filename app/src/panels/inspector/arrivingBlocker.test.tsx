import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));

import type { DepositTypeView } from "../../generated/DepositTypeView";
import { bindStores } from "../../store/bindStores";
import { runOp } from "../../store/editor/editorEdits";
import { depositTypeView, editResult, planetPage } from "../../store/fixture";
import { useSceneStore } from "../../store/sceneStore";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { later } from "../../test/wait";
import { landPage, render } from "./entity/bodies/bodyPageFixture";
import { open, resetStores, SYSTEM } from "./inspectorFixture";
import { BodySelectionView } from "./selection/BodySelectionView";

bindStores();

const [WORLD, OTHER] = [100, 101];
const OP = { type: "AddDeposit", body: WORLD, kind: "d_blocker_9" } as const;

const blocker = (key: string) => depositTypeView(key, { name: `Name of ${key}`, blocker: true });
const blockers = (n: number) => Array.from({ length: n }, (_, i) => `d_blocker_${i + 1}`);
const world = (kinds: readonly string[]) =>
  planetPage({ id: WORLD, deposits: kinds.map((kind, id) => ({ id, kind, swap_type: null })) });

/** What `html` lists, a row an edit added in brackets: the deposits, then the blockers. */
function listed(html: string): [deposits: string, blockers: string] {
  const rows = (part: string) =>
    [
      ...part.matchAll(
        /(<div>)?<div class="pl-dep[^"]*">.*?(?:Name of )?(d_blocker_\d+)|Show \d+ more/g,
      ),
    ]
      .map(([all, added, key]) => (key === undefined ? all : added ? `[${key}]` : key))
      .join(" ")
      .replace(/d_blocker_/g, "");
  const [before, after = ""] = html.split("Blockers · ");
  return [rows(before), rows(after)];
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
    expect(await settle()).toEqual(["", "1 2 3 4 5 6 7 8"]);

    const type = later<DepositTypeView[]>();
    mockedIpc.getDepositTypes.mockReturnValue(type.promise);
    mockedIpc.getPlanetPage.mockResolvedValue(world(blockers(9)));
    mockedIpc.applyOp.mockResolvedValue(
      editResult({ touched_entities: [{ kind: "planet", id: WORLD }] }),
    );
    await runOp(OP);
    expect(await settle()).toEqual(["[9]", "1 2 3 4 5 6 7 8"]);
    type.land([blocker("d_blocker_9")]);
    expect(await settle()).toEqual(["", "1 2 3 4 5 6 7 8 [9]"]);
  });

  it("counts no blocker as added when its type is read without an edit", async () => {
    const types = later<DepositTypeView[]>();
    mockedIpc.getDepositTypes.mockReturnValue(types.promise);
    const settle = await drawn(blockers(9));
    expect(await settle()).toEqual(["1 2 3 4 5 6 7 8 Show 1 more", ""]);
    types.land(blockers(9).map(blocker));
    expect(await settle()).toEqual(["", "1 2 3 4 5 6 7 8 Show 1 more"]);
  });
});
