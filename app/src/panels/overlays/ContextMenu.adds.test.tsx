import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { bindStores } from "../../store/bindStores";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { editResult, OPEN_RESULT, SCENARIO_RESULT } from "../../store/fixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useMegastructureAddStore } from "../../store/megastructures/megastructureAdd";
import { useMapPlacementStore } from "../../store/pickers/mapPlacementStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { beltKind, gameDataSummary, knownProblem, systemDetails } from "../../test/builders";
import { drawnBy, lastDrawn } from "../../test/drawn";
import { menuItem } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { inSystem, openWith } from "../../test/session";
import { newFeZone } from "../../lib/scenario/feZone";
import { SceneSpaceMenu } from "./contextMenu/SceneSpaceMenu";
import { Submenu } from "./contextMenu/Submenu";
import { BeltKindMenu, SystemAddMenu } from "./contextMenu/SystemAddMenu";

bindStores();

const SYSTEM = 0;
const KINDS = [
  beltKind("rocky_asteroid_belt", "Rocky Asteroid Belt"),
  beltKind("icy_asteroid_belt", "Icy Asteroid Belt", { look: "icy" }),
];
const addMenu = <SystemAddMenu target={{ kind: "systemAdd", system: SYSTEM }} frame={{}} />;
const draw = (menu: ReactElement) => drawnBy(() => renderToStaticMarkup(menu));
/** Every entry's own label, in order, as the menu lists them. */
const entries = (html: string) =>
  [...html.matchAll(/<button[^>]*>(.*?)<\/button>/g)].map(
    ([, inner]) => /^(?:<span class="context-submenu-label">)?([^<]*)/.exec(inner)![1],
  );

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT);
  useGameDataStore.setState({
    status: "ready",
    summary: gameDataSummary({ belt_kinds: KINDS }),
  });
  inSystem(systemDetails({ id: SYSTEM, inner_radius: 300 }));
  mockedIpc.applyOp.mockReset().mockResolvedValue(editResult());
});

describe("the menu of + Add…", () => {
  it("lists a planet, a belt and a megastructure in a save", () => {
    const html = draw(addMenu);
    expect(entries(html)).toEqual(["Planet or moon…", "Belt", "Megastructure…"]);
    menuItem(addMenu, "Megastructure…").props.onClick();
    expect(useMegastructureAddStore.getState().prompt).toEqual({ system: SYSTEM, spot: null });
  });

  it("lists a megastructure, an ambient object and a modifier in a scenario, and a zone while there is none", async () => {
    await openWith(SCENARIO_RESULT);
    const placed = ["Megastructure…", "Ambient object…", "Modifier…"];
    expect(entries(draw(addMenu))).toEqual(placed);
    useFileSessionStore.setState({ painted: true });
    expect(entries(draw(addMenu))).toEqual([...placed, "Fallen empire zone"]);
    const systems = new Map(useGalaxyStore.getState().systems);
    systems.set(SYSTEM, { ...systems.get(SYSTEM)!, fe_zone: newFeZone("e", 40) });
    useGalaxyStore.setState({ systems });
    expect(entries(draw(addMenu))).toEqual(placed);
  });

  it("greys out what is turned off, with why", () => {
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["AddBelt"] })] });
    expect(draw(addMenu)).toMatch(/<button[^>]*disabled=""[^>]*>Belt<span class="muted">[^<]*4\.7/);
  });
});

describe("the kinds of a new belt", () => {
  it("are the game data's, each waiting for a click on the map once picked", () => {
    const menu = <BeltKindMenu target={{ kind: "beltKinds", system: SYSTEM }} frame={{}} />;
    const html = draw(menu);
    expect(html).toContain("Rocky Asteroid Belt");
    expect(html).toContain("background:#a9cbd8");
    menuItem(menu, "Icy Asteroid Belt").props.onClick();
    expect(useMapPlacementStore.getState().waiting?.belt).toBe("icy_asteroid_belt");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("are asked for where the map was right-clicked, and the belt goes there at once", async () => {
    const target = { kind: "systemSpace", system: SYSTEM, x: 200, y: 0 } as const;
    draw(<SceneSpaceMenu target={target} frame={{}} />);
    const { label, children } = lastDrawn(({ type }) => type === Submenu && true, "a submenu") as {
      label: string;
      children: ReactElement;
    };
    expect(label).toBe("Add belt here (r 200)");
    menuItem(children, "Icy Asteroid Belt").props.onClick();
    await vi.waitFor(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
    expect(mockedIpc.applyOp.mock.calls[0][0]).toEqual({
      type: "AddBelt",
      system: SYSTEM,
      kind: "icy_asteroid_belt",
      radius: 200,
    });
  });
});
