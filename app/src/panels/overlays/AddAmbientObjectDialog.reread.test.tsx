import type { ReactElement } from "react";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
}));

import type { AmbientObjectView } from "../../generated/AmbientObjectView";
import { ready, WAITING, type Read } from "../../lib/read";
import { useAmbientObjectAddStore } from "../../store/megastructures/ambientObjectAdd";
import { bindStores } from "../../store/bindStores";
import { SCENARIO_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { ambientObjectView, systemDetails } from "../../test/builders";
import { drawnBy, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { inSystem, openWith } from "../../test/session";
import { BrowseDialog, type BrowseDialogProps } from "../browseDialog/BrowseDialog";
import { WindowFoot } from "../browseDialog/WindowFoot";
import { AddAmbientObjectDialog } from "./AddAmbientObjectDialog";

bindStores();

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

function opened() {
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(run(<AddAmbientObjectDialog />)));
      return "";
    }),
  );
  const draw = () => {
    host.render();
    // A row highlighted by an effect is drawn by the render after it.
    host.render();
  };
  draw();
  return { draw };
}

const list = () =>
  lastDrawn(
    ({ type }) => type === BrowseDialog,
    "the window",
  ) as unknown as BrowseDialogProps<string>;
const foot = () =>
  lastDrawn(({ type }) => type === WindowFoot, "its foot") as unknown as {
    disabled: boolean;
    onAct(): void;
  };

/** The object the list shows picked, and whether Add can be pressed. */
const choice = () => ({ picked: list().highlighted, add: !foot().disabled });

const views = (...keys: string[]): Read<Map<string, AmbientObjectView>> =>
  ready(new Map(keys.map((key) => [key, ambientObjectView(key, { name: key })])));

const OLD = views("a_wreck", "mod_statue");

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(SCENARIO_RESULT);
  inSystem(systemDetails({ id: 0 }));
  useGameDataStore.setState({ status: "ready", ambientObjects: OLD });
  mockedIpc.addAmbientObject.mockClear();
});

/** Opens the dialog, `last` being the object added last. */
function open(last: string | null) {
  useAmbientObjectAddStore.setState({ prompt: { system: 0, at: { x: 0, y: 112 } }, last });
  return opened();
}

it.each([
  ["added last", "mod_statue"],
  ["picked in the dialog", null],
])("picks nothing once a reload loses the object %s", (_, last) => {
  const { draw } = open(last);
  if (last === null) list().onHighlight("mod_statue");
  draw();
  expect(choice()).toEqual({ picked: "mod_statue", add: true });

  useGameDataStore.setState({
    ambientObjects: WAITING,
    heldLists: { ambientObjects: OLD },
  });
  draw();
  expect(choice()).toEqual({ picked: "mod_statue", add: false });
  foot().onAct();

  useGameDataStore.setState({ ambientObjects: views("a_wreck", "z_statue"), heldLists: {} });
  draw();
  draw();
  expect(choice()).toEqual({ picked: null, add: false });
  foot().onAct();
  expect(mockedIpc.addAmbientObject).not.toHaveBeenCalled();
});

it("keeps its search and its list while the objects are read again, so neither loses the focus", () => {
  const { draw } = open("mod_statue");
  list().onQuery("statue");
  draw();
  useGameDataStore.setState({ ambientObjects: WAITING, heldLists: { ambientObjects: OLD } });
  draw();
  expect(list()).toMatchObject({ keys: ["mod_statue"], query: "statue", unread: false });
  list().onQuery("stat");
  draw();
  expect(list().query).toBe("stat");

  useGameDataStore.setState({ ambientObjects: OLD, heldLists: {} });
  draw();
  expect(choice()).toEqual({ picked: "mod_statue", add: true });
});

it("keeps the first object picked when a reload lists another before it", () => {
  const { draw } = open(null);
  expect(choice()).toEqual({ picked: "a_wreck", add: true });
  useGameDataStore.setState({ ambientObjects: views("a_statue", "a_wreck") });
  draw();
  expect(choice()).toEqual({ picked: "a_wreck", add: true });
});

it("goes to the first object found when the search leaves out the one picked", () => {
  const { draw } = open("mod_statue");
  list().onQuery("wreck");
  draw();
  expect(choice()).toEqual({ picked: "a_wreck", add: true });

  list().onQuery("nothing like it");
  draw();
  expect(choice()).toEqual({ picked: null, add: false });
});
