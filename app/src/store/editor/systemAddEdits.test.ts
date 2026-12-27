import { beforeEach, describe, expect, it } from "vitest";

import type { SystemNode } from "../../generated/SystemNode";
import { NEEDS_GAME_DATA, NEEDS_STELLARIS_4 } from "../../lib/addSystem";
import { t } from "../../lib/i18n/index";
import {
  addedNode,
  editor,
  openFixtureSave,
  sessionError,
  withAddedSystems,
} from "../editorFixture";
import { useFileSessionStore } from "../fileSessionStore";
import { loadGameData } from "../gameDataFixture";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { editResult, saveMeta } from "../fixture";
import {
  addBuiltSystemAt,
  addRandomSystemAt,
  addRolledSystemAt,
  addSpecialSystemAt,
  addSystemRefusalAt,
  renameAddedSystem,
  rerollSystem,
} from "./systemAddEdits";
import { useToolStore } from "../toolStore";
import { described, placedNode } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";

const addRandomSystem = mockedIpc.addRandomSystem;
const addSpecialSystem = mockedIpc.addSpecialSystem;
beforeEach(async () => {
  await openFixtureSave();
  await loadGameData();
});

describe("adding a system to a save", () => {
  it("rolls one at the point in one edit and selects it", async () => {
    const system = addedNode(6, -50, -20);
    addRandomSystem.mockResolvedValueOnce(editResult({ delta: { systems: [system] } }));
    mockedIpc.getSystem.mockResolvedValueOnce({ system, neighbours: [], nebula: null });

    expect(await addRandomSystemAt(-50, -20, "sc_m")).toBe(true);

    const [seed, x, y, pick, links] = addRandomSystem.mock.calls[0];
    expect(Number.isSafeInteger(seed)).toBe(true);
    expect([x, y, pick, links]).toEqual([-50, -20, { kind: "class", star_class: "sc_m" }, []]);
    expect(editor().selection).toEqual([6]);
    expect(editor().inspected?.system.id).toBe(6);
  });

  it("gives each roll a fresh seed", async () => {
    addRandomSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
    await addRandomSystemAt(-50, -20);
    await addRandomSystemAt(-50, -20);
    const [first, second] = addRandomSystem.mock.calls.map(([seed]) => seed);
    expect(first).not.toBe(second);
  });

  it("undoing the add clears the selection", async () => {
    const system = addedNode(6, -50, -20);
    addRandomSystem.mockResolvedValueOnce(editResult({ delta: { systems: [system] } }));
    mockedIpc.getSystem.mockResolvedValueOnce({ system, neighbours: [], nebula: null });
    await addRandomSystemAt(-50, -20);
    mockedIpc.undo.mockResolvedValueOnce(
      editResult({ delta: { systems: [], removed: [6] }, history: { undo: [], redo: [] } }),
    );

    await editor().undo();

    expect(editor().selection).toEqual([]);
    expect(editor().inspected).toBeNull();
  });

  it("reports a refused spot without asking the core", async () => {
    expect(await addRandomSystemAt(0, 0)).toBe(false);
    expect(addRandomSystem).not.toHaveBeenCalled();
    expect(sessionError()).toMatch(/^.+ is already at this point$/);
  });
});

describe("placing a system as the window rolled it", () => {
  it("sends the seed it was shown from, joined to the systems near it when asked", async () => {
    addRandomSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
    const pick = { kind: "stars", count: 2 } as const;
    await addRolledSystemAt(7, -50, -20, pick, false);
    await addRolledSystemAt(8, -50, -20, pick, true);
    const [alone, joined] = addRandomSystem.mock.calls;
    expect(alone).toEqual([7, -50, -20, pick, []]);
    expect(joined.slice(0, 4)).toEqual([8, -50, -20, pick]);
    expect(joined[4].length).toBeGreaterThan(0);
  });
});

describe("adding a system to a save under symmetry", () => {
  const added = () => mockedIpc.addRandomSystems.mock.calls.map(([args]) => args);
  const turn = (n: 2 | 4) => useToolStore.setState({ symmetry: { kind: "rotate", n } });

  beforeEach(() => {
    addRandomSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
    mockedIpc.addRandomSystems.mockResolvedValue(editResult({ delta: { systems: [] } }));
  });

  it("rolls one at each image in one edit, each from its own roll", async () => {
    turn(4);
    expect(await addRolledSystemAt(7, -50, -20, { kind: "random" }, false)).toBe(true);
    const pick = { kind: "random" };
    expect(added()).toEqual([
      {
        seed: 7,
        systems: [
          { x: -50, y: -20, pick },
          { x: 20, y: -50, pick },
          { x: 50, y: 20, pick },
          { x: -20, y: 50, pick },
        ],
        lanes: [],
        description: described("Added 4 systems"),
      },
    ]);
    expect(addRandomSystem).not.toHaveBeenCalled();
  });

  it("builds the player's own stars at each image too", async () => {
    turn(2);
    const built = { layout: "pair", stars: ["pc_g_star", "pc_m_star"], starClass: null };
    expect(await addBuiltSystemAt(7, -50, -20, { ...built, planets: false }, false)).toBe(true);
    const pick = {
      kind: "built",
      layout: "pair",
      stars: built.stars,
      star_class: null,
      planets: false,
    };
    expect(added().map(({ systems }) => systems)).toEqual([
      [
        { x: -50, y: -20, pick },
        { x: 50, y: 20, pick },
      ],
    ]);
    expect(mockedIpc.addBuiltSystem).not.toHaveBeenCalled();
  });

  it("joins each to the systems near it", async () => {
    const { applyDelta } = useGalaxyStore.getState();
    applyDelta({ systems: [placedNode(20, 60, 45), placedNode(21, -60, -45)] });
    turn(2);
    await addRolledSystemAt(7, 55, 60, { kind: "random" }, true);
    const [{ lanes, description }] = added();
    const ends = lanes.map(([a, b]) => [
      a.kind === "new" ? a.index : null,
      b.kind === "held" ? b.system : null,
    ]);
    expect(ends).toContainEqual([0, 20]);
    expect(ends).toContainEqual([1, 21]);
    expect(description).toEqual(described(`Added 2 systems and ${lanes.length} lanes`));
  });

  it("leaves out a copy where a system stands, and the copies one on the axis would make", async () => {
    withAddedSystems();
    turn(4);
    await addRolledSystemAt(7, -20, 50, { kind: "random" }, false);
    expect(added().map(({ systems }) => systems.map(({ x, y }) => [x, y]))).toEqual([
      [
        [-20, 50],
        [20, -50],
      ],
    ]);

    useToolStore.setState({ symmetry: { kind: "mirror", axis: "y" } });
    await addRolledSystemAt(8, 0.1, 40, { kind: "random" }, false);
    expect(mockedIpc.addRandomSystems).toHaveBeenCalledTimes(1);
    expect(addRandomSystem.mock.calls).toEqual([[8, 0.1, 40, { kind: "random" }, []]]);
  });

  it("keeps a copy the shape's gap from other systems, the one pointed at going where it was put", async () => {
    useGalaxyStore.getState().applyDelta({
      systems: [placedNode(20, 20.5, -50.5), placedNode(21, 50, 29), placedNode(22, -50.7, -20)],
    });
    turn(4);
    await addRolledSystemAt(7, -50, -20, { kind: "random" }, false);
    expect(added().map(({ systems }) => systems.map(({ x, y }) => [x, y]))).toEqual([
      [
        [-50, -20],
        [-20, 50],
      ],
    ]);
    expect(useFileSessionStore.getState().notice).toBe(
      "2 copies are left out because they have no room.",
    );

    useToolStore.setState({ symmetry: { kind: "mirror", axis: "y" } });
    await addRolledSystemAt(8, 4, 40, { kind: "random" }, false);
    expect(useFileSessionStore.getState().notice).toBe(
      "1 copy is left out because it has no room.",
    );
    expect(mockedIpc.addRandomSystems).toHaveBeenCalledTimes(1);
    expect(addRandomSystem.mock.calls).toEqual([[8, 4, 40, { kind: "random" }, []]]);
  });

  it("adds a special system once", async () => {
    addSpecialSystem.mockResolvedValueOnce(editResult({ delta: { systems: [] } }));
    turn(4);
    expect(await addSpecialSystemAt(7, -50, -20, "trappist_initializer", false, false)).toBe(true);
    expect(addSpecialSystem).toHaveBeenCalledTimes(1);
    expect(mockedIpc.addRandomSystems).not.toHaveBeenCalled();
  });
});

describe("placing a special layout", () => {
  const trappist = (extra: Partial<SystemNode> = {}) =>
    addedNode(6, -50, -20, { initializer: "trappist_initializer", star_class: "sc_m", ...extra });

  it("adds it at the point in one edit and selects it", async () => {
    const system = trappist();
    addSpecialSystem.mockResolvedValueOnce(editResult({ delta: { systems: [system] } }));
    mockedIpc.getSystem.mockResolvedValue({ system, neighbours: [], nebula: null });

    expect(await addSpecialSystemAt(7, -50, -20, "trappist_initializer", false, false)).toBe(true);

    expect(addSpecialSystem.mock.calls).toEqual([[7, -50, -20, "trappist_initializer", false, []]]);
    expect(editor().selection).toEqual([6]);
    expect(editor().inspected?.system.id).toBe(6);
    expect(addRandomSystem).not.toHaveBeenCalled();
  });

  it("rolls it again as it was built, and a new class rolls a regular system", async () => {
    useGalaxyStore.getState().applyDelta({ systems: [trappist()] });
    mockedIpc.rerollSystem.mockResolvedValue(editResult());

    expect(await rerollSystem(6)).toBe(true);
    expect(await rerollSystem(6, "sc_g")).toBe(true);
    expect(await rerollSystem(6, null)).toBe(true);

    expect(mockedIpc.rerollSystem.mock.calls.map(([id, , pick]) => [id, pick])).toEqual([
      [6, { kind: "same" }],
      [6, { kind: "class", star_class: "sc_g" }],
      [6, { kind: "random" }],
    ]);
  });

  it("reports a refused spot without asking the core", async () => {
    expect(await addSpecialSystemAt(7, 0, 0, "trappist_initializer", true, true)).toBe(false);
    expect(addSpecialSystem).not.toHaveBeenCalled();
    expect(sessionError()).toMatch(/^.+ is already at this point$/);
  });
});

describe("why a system cannot be added", () => {
  const asIs = async () => {};

  it.each([
    ["is null on a clear spot of a loaded 4.x save", asIs, [-50, -20], null],
    ["is null past the galaxy's radius of 60 but within 90", asIs, [85, 0], null],
    ["is null 3 units from a system, nearer than the game spawns one", asIs, [3, 0], null],
    [
      "names the system on the spot",
      asIs,
      [0, 0],
      {
        limit: "tooClose",
        reason: expect.stringMatching(/^.+ is already at this point$/),
      },
    ],
    [
      "names how far out a system may stand, half again past the galaxy's radius",
      asIs,
      [100, 0],
      {
        reason: "Too far outside the galaxy: systems can be placed up to 90 from the centre",
        limit: "outside",
        reach: 90,
      },
    ],
    [
      "asks for game data",
      () => useGameDataStore.getState().unload(),
      [-50, -20],
      expect.objectContaining({ reason: t(NEEDS_GAME_DATA) }),
    ],
    [
      "asks for a Stellaris 4 save",
      async () => useFileSessionStore.setState({ meta: saveMeta({ version: "Libra v3.4.5" }) }),
      [-50, -20],
      expect.objectContaining({ reason: t(NEEDS_STELLARIS_4) }),
    ],
    [
      "is null for an Ironman save",
      async () => useFileSessionStore.setState({ meta: saveMeta({ ironman: true }) }),
      [-50, -20],
      null,
    ],
  ] as const)("%s", async (_case, arrange, [x, y], refusal) => {
    await arrange();
    expect(addSystemRefusalAt(x, y)).toEqual(refusal);
  });
});

describe("editing a system added this session", () => {
  it("rolls it again with the class asked for", async () => {
    const [six] = withAddedSystems();
    mockedIpc.rerollSystem.mockResolvedValueOnce(
      editResult({ delta: { systems: [{ ...six, star_class: "sc_m" }] } }),
    );

    expect(await rerollSystem(6, "sc_m")).toBe(true);

    const [id, seed, pick] = mockedIpc.rerollSystem.mock.calls[0];
    expect([id, pick]).toEqual([6, { kind: "class", star_class: "sc_m" }]);
    expect(Number.isSafeInteger(seed)).toBe(true);
    expect(useGalaxyStore.getState().systems.get(6)?.star_class).toBe("sc_m");
  });

  it("leaves a system the file already held alone", async () => {
    expect(await rerollSystem(0, null)).toBe(false);
    expect(await renameAddedSystem(0, "Dorellion")).toBe(false);
    expect(mockedIpc.rerollSystem).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("renames it with one op", async () => {
    withAddedSystems();
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());

    expect(await renameAddedSystem(6, "  Dorellion ")).toBe(true);

    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "RenameSystem",
      system: 6,
      name: "Dorellion",
    });
  });
});
