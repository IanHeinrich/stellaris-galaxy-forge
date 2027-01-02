import { beforeEach, describe, expect, it, vi } from "vitest";

import { ready } from "../../lib/read";
import {
  beltKind,
  gameDataSummary,
  orbitClasses,
  orbitSystem,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { useDetailsStore } from "../detailsStore";
import { openFixtureSave, openFixtureScenario } from "../editorFixture";
import { editResult } from "../fixture";
import { useGameDataStore } from "../gameDataStore";
import { useAmbientObjectAddStore } from "../megastructures/ambientObjectAdd";
import { useMegastructureAddStore } from "../megastructures/megastructureAdd";
import { sceneSystem } from "../sceneStore";
import { run } from "../commands";
import { useAddBodyStore } from "./addBodyStore";
import { useMapPlacementStore } from "./mapPlacementStore";
import { startAdd, waitForBelt } from "./systemAdds";
import { useSystemModifierPickerStore } from "./systemModifierPickerStore";

const SYSTEM = 0;
const placement = () => useMapPlacementStore.getState();

/** The game data loaded, with the system read on the galaxy map. */
function loaded(): void {
  vi.clearAllMocks();
  useGameDataStore.setState({
    status: "ready",
    planetClasses: orbitClasses(),
    ambientObjects: ready(new Map()),
    summary: gameDataSummary({ belt_kinds: [beltKind("icy_asteroid_belt", "Icy Asteroid Belt")] }),
  });
  useDetailsStore.setState({
    details: new Map([
      [
        SYSTEM,
        systemDetails({ id: SYSTEM, planets: orbitSystem({ id: 0 }).planets, inner_radius: 300 }),
      ],
    ]),
  });
  mockedIpc.applyOp.mockResolvedValue(editResult());
}

describe("a belt added from a system's page", () => {
  beforeEach(async () => {
    await openFixtureSave();
    loaded();
  });

  it("waits in the system's view under its name, and goes as far out as the click", async () => {
    waitForBelt(SYSTEM, "icy_asteroid_belt");
    expect(sceneSystem()).toBe(SYSTEM);
    expect(placement().waiting?.name()).toBe("Icy Asteroid Belt");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    expect(await placement().placeAt(129, -172)).toBe(true);
    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "AddBelt", system: SYSTEM, kind: "icy_asteroid_belt", radius: 215 },
    ]);
    expect(placement().waiting).toBeNull();
  });

  it("adds nothing after Escape", async () => {
    waitForBelt(SYSTEM, "icy_asteroid_belt");
    run("clearSelection", false, { focusSearch: vi.fn(), browseInitializers: vi.fn() });
    expect(placement().waiting).toBeNull();
    expect(await placement().placeAt(129, -172)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(sceneSystem(), "the view stays").toBe(SYSTEM);
  });

  it("gives way to a window opened over it", () => {
    for (const add of ["planet", "megastructure"] as const) {
      waitForBelt(SYSTEM, "icy_asteroid_belt");
      startAdd(add, SYSTEM);
      expect(placement().waiting, add).toBeNull();
    }
  });
});

describe("what each add of a system's page opens", () => {
  it("is the window of planets and of megastructures in a save, with no spot yet", async () => {
    await openFixtureSave();
    loaded();
    startAdd("planet", SYSTEM);
    expect(useAddBodyStore.getState()).toMatchObject({
      system: SYSTEM,
      spot: null,
      around: null,
    });
    startAdd("megastructure", SYSTEM);
    expect(useMegastructureAddStore.getState().prompt).toEqual({ system: SYSTEM, spot: null });
  });

  it("is the window of ambient objects and of modifiers in a scenario, and a zone at once", async () => {
    await openFixtureScenario();
    loaded();
    startAdd("ambientObject", SYSTEM);
    expect(useAmbientObjectAddStore.getState().prompt).toEqual({ system: SYSTEM, at: null });
    startAdd("modifier", SYSTEM);
    expect(useSystemModifierPickerStore.getState().target?.system).toBe(SYSTEM);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    startAdd("zone", SYSTEM);
    await vi.waitFor(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
    expect(mockedIpc.applyOp.mock.calls[0][0]).toMatchObject({ type: "SetFeZone" });
  });
});
