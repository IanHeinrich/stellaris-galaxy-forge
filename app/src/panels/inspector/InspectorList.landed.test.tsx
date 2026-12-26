import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));

import type { EditResult } from "../../generated/EditResult";
import { bindStores } from "../../store/bindStores";
import { runOp } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { editResult, OPEN_RESULT } from "../../store/fixture";
import { useInspectorStore, type EntityRef } from "../../store/inspectorStore";
import { holdPage, readPage } from "../../store/pages/pageFixture";
import { lastAnswer, usePageStore } from "../../store/pages/pageStore";
import { useSceneStore } from "../../store/sceneStore";
import { resetStores } from "../../store/storeFixture";
import { leaderView } from "../../test/builders";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { FlagSpreadBlock } from "./flags/FlagSpreadBlock";
import { InspectorList } from "./InspectorList";

bindStores();

const EMPIRE = 7;
const PAGE: EntityRef = { kind: "country", id: EMPIRE };
const OP = { type: "RenameSystem", system: 1, name: "Sol" } as const;
const TOUCHED: Partial<EditResult> = { touched_entities: [{ kind: "country", id: EMPIRE }] };

const leaders = (n: number) => Array.from({ length: n }, (_, i) => leaderView({ id: i + 1 }));
const show = (ref: EntityRef) => useInspectorStore.setState({ stack: [{ ref, label: "" }] });

/** Draws the empire's leaders as its page lists them, answering the ids of those just added. */
function leaderList() {
  const host = hookHost(() => {
    const items = lastAnswer(usePageStore.getState().held, "leaders", EMPIRE) ?? [];
    return renderToStaticMarkup(
      <InspectorList
        id="leaders"
        items={items}
        itemKey={({ id }) => id}
        row={({ id }) => <i>{id}</i>}
      />,
    );
  });
  return () =>
    [...host.render().matchAll(/<span hidden=""><\/span><i>(\d+)<\/i>/g)].map((m) => Number(m[1]));
}

/** The leaders read again, with `n` of them. */
async function readLeaders(n: number): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValue(leaders(n));
  await readPage("leaders", EMPIRE);
}

beforeEach(async () => {
  vi.clearAllMocks();
  resetStores();
  await openWith(OPEN_RESULT);
  show(PAGE);
  holdPage("leaders", EMPIRE, leaders(9));
  mockedIpc.applyOp.mockImplementation(async () => editResult(TOUCHED));
});

it("an edit's row counts once the read after it has landed, and what is read later doesn't", async () => {
  const added = leaderList();
  expect(added()).toEqual([]);
  await runOp(OP);
  expect(added()).toEqual([]);
  await readLeaders(10);
  expect(added()).toEqual([10]);

  usePageStore.getState().noteGameData();
  holdPage("leaders", EMPIRE, leaders(12));
  expect(added()).toEqual([10]);
});

it("the first row an edit adds to an empty list counts, and those a read fills it with don't", async () => {
  holdPage("leaders", EMPIRE, []);
  const added = leaderList();
  added();
  await runOp(OP);
  added();
  await readLeaders(1);
  expect(added()).toEqual([1]);

  holdPage("leaders", EMPIRE, []);
  const filled = leaderList();
  filled();
  holdPage("leaders", EMPIRE, leaders(3));
  expect(filled()).toEqual([]);
});

it("a row an undo brings back doesn't count, and one a redo makes again does", async () => {
  await runOp(OP);
  await readLeaders(9);
  const added = leaderList();
  added();
  const { entry } = editResult();
  mockedIpc.undo.mockResolvedValue(
    editResult({ ...TOUCHED, history: { undo: [], redo: [entry] } }),
  );
  await useEditorStore.getState().undo();
  await readLeaders(10);
  expect(added()).toEqual([]);

  mockedIpc.redo.mockResolvedValue(
    editResult({ ...TOUCHED, history: { undo: [entry], redo: [] } }),
  );
  await useEditorStore.getState().redo();
  await readLeaders(11);
  expect(added()).toEqual([11]);
});

it("an edit counts on the page it was asked from, whatever else is on its way", async () => {
  show({ kind: "country", id: 8 });
  const elsewhere = runOp(OP);
  show(PAGE);
  const added = leaderList();
  added();
  const here = runOp(OP);
  await elsewhere;
  holdPage("leaders", EMPIRE, leaders(10));
  expect(added()).toEqual([]);
  await here;
  await readLeaders(11);
  expect(added()).toEqual([11]);
});

const SENDS = { lock: { sending: false }, where: null, report: () => undefined };

it("the flags of another selected system aren't added ones, and a flag added to all of them is", async () => {
  const flags = new Map([
    [1, ["guardian"]],
    [2, ["guardian"]],
    [3, ["guardian", "hostile_system"]],
  ]);
  show({ kind: "selection" });
  useEditorStore.setState({ selection: [1, 2] });
  const host = hookHost(() =>
    renderToStaticMarkup(
      <FlagSpreadBlock
        kind="system"
        held={useEditorStore.getState().selection.map((system) => ({
          holder: { kind: "system" as const, system },
          names: flags.get(system) ?? [],
        }))}
        system={null}
        sends={SENDS}
      />,
    ),
  );
  const added = () =>
    [
      ...host
        .render()
        .matchAll(/<span hidden=""><\/span><div id="[^"]*" role="group" aria-label="([^"]*)"/g),
    ].map((m) => m[1]);
  added();
  useEditorStore.setState({ selection: [1, 2, 3] });
  expect(added()).toEqual([]);

  await runOp(OP);
  for (const names of flags.values()) names.push("new_flag");
  expect(added()).toEqual(["new_flag"]);

  useEditorStore.setState({ selection: [1, 2] });
  expect(added()).toEqual([]);
});

it("the rows of another selected body aren't added ones", () => {
  show({ kind: "bodies", system: 1 });
  useSceneStore.setState({ bodySelection: { system: 1, ids: [1, 2] } });
  const added = leaderList();
  added();
  useSceneStore.setState({ bodySelection: { system: 1, ids: [1, 2, 3] } });
  holdPage("leaders", EMPIRE, leaders(10));
  expect(added()).toEqual([]);
});
