import { beforeEach, describe, expect, it, vi } from "vitest";

import { run } from "../commands";
import { editor, openFixtureSave, openFixtureScenario, sessionError } from "../editorFixture";
import { useEditorStore } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useQuestionStore } from "../questionStore";
import { SCENARIO_RESULT, SYSTEMS, editResult, node } from "../fixture";
import { applyOp } from "./editorEdits";
import { canDelete, deletableSelection, deleteSelection, removeSystems } from "./removalEdits";
import { addSystemAt } from "./systemAddEdits";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { described } from "../../test/builders";
import { detail } from "../../test/builders";
import { askedTexts, questions } from "../../test/questions";

beforeEach(() => openFixtureScenario());

describe("adding and removing systems", () => {
  it("addSystemAt sends AddSystem at the point and selects what comes back", async () => {
    const added = node(9, "", -120, 45, "sc_g");
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ delta: { systems: [added] } }));
    mockedIpc.getSystem.mockResolvedValueOnce({ system: added, neighbours: [], nebula: null });

    await addSystemAt(-120, 45);

    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddSystem",
      system: null,
      x: -120,
      y: 45,
      name: null,
      initializer: null,
      spawn_weight: null,
      spawn_script: null,
    });
    expect(useGalaxyStore.getState().systems.get(9)).toEqual(added);
    expect(editor().selection).toEqual([9]);
    expect(editor().inspected?.system.id).toBe(9);
  });

  it("addSystemAt selects the system its own edit added, whatever lands while it reclassifies", async () => {
    const mine = node(9, "", -120, 45, "sc_g");
    const later = node(10, "", 200, 200, "sc_g");
    mockedIpc.applyOp
      .mockResolvedValueOnce(editResult({ delta: { systems: [mine] }, reclassifies: true }))
      .mockResolvedValueOnce(editResult({ delta: { systems: [later] } }));
    mockedIpc.getSystem.mockImplementation(async (id) => ({
      system: id === 9 ? mine : later,
      neighbours: [],
      nebula: null,
    }));
    const selected: number[][] = [];
    const unsubscribe = useEditorStore.subscribe((state, prev) => {
      if (state.selection !== prev.selection) selected.push(state.selection);
    });

    await Promise.all([addSystemAt(-120, 45), addSystemAt(200, 200)]);
    unsubscribe();

    expect(selected).toEqual([[10], [9]]);
  });

  it("addSystemAt carries the initializer and its spawn weight", async () => {
    const added = node(9, "", 10, -4, "sc_g");
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ delta: { systems: [added] } }));
    mockedIpc.getSystem.mockResolvedValueOnce({ system: added, neighbours: [], nebula: null });

    expect(await addSystemAt(10, -4, "empire_init_01", 1)).toBe(true);

    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddSystem",
      system: null,
      x: 10,
      y: -4,
      name: null,
      initializer: "empire_init_01",
      spawn_weight: 1,
      spawn_script: null,
    });
    expect(editor().selection).toEqual([9]);
  });

  it("addSystemAt under the Paint a Galaxy profile writes the seat as script in the one op, keyed to the next id", async () => {
    await openFixtureScenario({ ...SCENARIO_RESULT, painted: true });
    const added = node(6, "", 10, -4, "sc_g");
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ delta: { systems: [added] } }));
    mockedIpc.getSystem.mockResolvedValueOnce({ system: added, neighbours: [], nebula: null });

    expect(await addSystemAt(10, -4, "empire_init_01", 1)).toBe(true);

    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddSystem",
      system: null,
      x: 10,
      y: -4,
      name: null,
      initializer: "empire_init_01",
      spawn_weight: null,
      spawn_script: { paint_a_galaxy: { kind: "enabled", random_value: 6, player: false } },
    });
    expect(editor().selection).toEqual([6]);

    mockedIpc.applyOp.mockClear();
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ delta: { systems: [added] } }));
    await addSystemAt(10, -4, null, null);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("a refused AddSystem selects nothing", async () => {
    mockedIpc.applyOp.mockRejectedValueOnce({
      kind: "op",
      message: detail("a save cannot add systems"),
    });

    await addSystemAt(1, 2);

    expect(editor().selection).toEqual([]);
    expect(sessionError()).toBe("a save cannot add systems");
  });

  it.each([
    [1, "Delete Alpha Centauri and its 4 lanes?"],
    [0, "Delete Sol and its 1 lane?"],
    [5, "Delete Deneb?"],
  ])("removeSystems asks about %i and sends nothing when declined", async (id, question) => {
    questions.mockReturnValueOnce(null);

    await removeSystems([id]);

    expect(askedTexts()).toEqual([question]);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("removes nothing once the file it asked about is closed", async () => {
    questions.mockReset();
    const removing = removeSystems([5]);
    await until(() => expect(useQuestionStore.getState().asked).not.toBeNull());
    await useFileSessionStore.getState().close();

    expect(useQuestionStore.getState().asked).toBeNull();
    expect(await removing).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("removes nothing when an edit lands while it asks", async () => {
    questions.mockReset();
    const removing = removeSystems([5]);
    await until(() => expect(useQuestionStore.getState().asked).not.toBeNull());
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    await applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });

    expect(useQuestionStore.getState().asked).toBeNull();
    expect(await removing).toBe(false);
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
  });

  it("removeSystems drops the system from the galaxy, the selection and the inspector", async () => {
    await editor().select(1);
    editor().setHover(1);
    expect(editor().inspected?.system.id).toBe(1);
    const neighbours = SYSTEMS.filter((s) => s.lanes.some((l) => l.to === 1)).map((s) => ({
      ...s,
      lanes: s.lanes.filter((l) => l.to !== 1),
    }));
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({ delta: { systems: neighbours, removed: [1] } }),
    );

    await removeSystems([1]);

    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "RemoveSystem", system: 1 });
    expect(useGalaxyStore.getState().systems.has(1)).toBe(false);
    expect(useGalaxyStore.getState().systems.get(0)?.lanes).toEqual([]);
    expect(editor().selection).toEqual([]);
    expect(editor().hover).toBeNull();
    expect(editor().inspected).toBeNull();
  });

  it("removeSystems of an unknown id asks nothing", async () => {
    await removeSystems([99]);

    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});

describe("deleting a selection of systems", () => {
  const effects = { focusSearch: vi.fn(), browseInitializers: vi.fn() };

  beforeEach(() => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
  });

  it.each([
    {
      selection: [0, 1, 2],
      question: "Delete 3 systems and their 4 lanes?",
      op: {
        type: "Batch",
        description: described("Deleted 3 systems"),
        ops: [{ type: "RemoveSystems", systems: [0, 1, 2] }],
      },
    },
    {
      selection: [1],
      question: "Delete Alpha Centauri and its 4 lanes?",
      op: { type: "RemoveSystem", system: 1 },
    },
  ])(
    "Delete on $selection asks, counting each lane touching them once, then removes them as one edit",
    async ({ selection, question, op }) => {
      await editor().setSelection(selection, "replace");
      run("deleteSelection", false, effects);
      await until(() => expect(mockedIpc.applyOp).toHaveBeenCalled());
      expect(askedTexts()).toEqual([question]);
      expect(mockedIpc.applyOp).toHaveBeenCalledWith(op);
    },
  );

  it("names the selection as deletable on a scenario, and nothing on a save", async () => {
    await editor().setSelection([0, 1], "replace");
    expect(deletableSelection(editor())).toEqual({ kind: "systems", ids: [0, 1] });
    expect(canDelete(editor())).toBe(true);

    await openFixtureSave();
    await editor().setSelection([0, 1], "replace");
    expect(canDelete(editor())).toBe(false);
    await deleteSelection();
    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});
