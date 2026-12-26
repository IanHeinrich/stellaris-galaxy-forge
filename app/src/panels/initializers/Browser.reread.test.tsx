import type { ReactElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("../browseDialog/useBeside", () => ({ useBeside: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
}));

import { editResult, initializerView, initPlanetView, SYSTEMS } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { RANDOM_KEY, useInitializerBrowserStore } from "../../store/initializerBrowserStore";
import { drawnBrowseKeys, drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { ready, WAITING } from "../../lib/read";
import { ListBox } from "../browseDialog/ListBox";
import { InitializerBrowser } from "./Browser";

const HOME = initializerView({ name: "empire_init_01" });
const SOL = initializerView({
  name: "sol_system",
  planets: [initPlanetView({ name: "NAME_Sol", class: "sc_g" })],
});
const LIST = [HOME, SOL];

const browser = () => useInitializerBrowserStore.getState();

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

/** The open browser, its own effects and the dialog's run after each render. */
function opened() {
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(run(<InitializerBrowser />)));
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

/** The row the list shows as highlighted, and whether Assign can be pressed. */
function choice(): { row: unknown; assign: boolean } {
  const { highlighted } = lastDrawn(({ type }) => type === ListBox, "the list");
  return { row: highlighted, assign: drawnButton("Assign").disabled !== true };
}

function press(key: string): void {
  drawnBrowseKeys()({ key, target: {}, preventDefault: () => undefined });
}

beforeEach(() => {
  vi.clearAllMocks();
  stubPrefs();
  vi.stubGlobal("HTMLElement", class {});
  mockedIpc.applyOp.mockResolvedValue(editResult());
  useGameDataStore.setState({ status: "ready", initializers: ready(LIST), names: new Map() });
  const systems = new Map(SYSTEMS.map((s) => [s.id, s]));
  systems.set(2, { ...systems.get(2)!, initializer: SOL.name });
  useGalaxyStore.setState({ galaxy: null, systems });
  useInitializerBrowserStore.setState({ query: "", group: null, highlighted: null });
  browser().openFor([2]);
});

describe("the initializers read again with the browser open", () => {
  it("leave the highlight where it is, with Assign off until they are here", () => {
    const { draw } = opened();
    expect(choice()).toEqual({ row: SOL.name, assign: true });

    useGameDataStore.setState({ status: "loading", initializers: WAITING });
    draw();
    expect(browser().highlighted).toBe(SOL.name);
    expect(drawnButton("Assign").disabled).toBe(true);
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    useGameDataStore.setState({ status: "ready", initializers: ready([...LIST]) });
    draw();
    expect(choice()).toEqual({ row: SOL.name, assign: true });
  });

  it("highlight nothing once the row is gone, until the player picks one", () => {
    const { draw } = opened();
    useGameDataStore.setState({ initializers: WAITING });
    draw();
    useGameDataStore.setState({ initializers: ready([HOME]) });
    draw();
    draw();
    expect(choice()).toEqual({ row: null, assign: false });
    press("Enter");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    press("ArrowDown");
    draw();
    expect(choice()).toEqual({ row: RANDOM_KEY, assign: true });
  });

  it("highlight nothing where the search no longer finds the row by its name", () => {
    useGameDataStore.setState({ names: new Map([["NAME_Sol", "Home of man"]]) });
    browser().setQuery("home of man");
    const { draw } = opened();
    expect(choice()).toEqual({ row: SOL.name, assign: true });

    useGameDataStore.setState({ names: new Map([["NAME_Sol", "Heimat"]]) });
    draw();
    expect(choice()).toEqual({ row: null, assign: false });
  });
});

describe("the highlight as the player searches", () => {
  it("goes to the first row found when the search leaves its row out", () => {
    const { draw } = opened();
    browser().setQuery("empire_init");
    draw();
    expect(choice()).toEqual({ row: RANDOM_KEY, assign: true });
  });
});
