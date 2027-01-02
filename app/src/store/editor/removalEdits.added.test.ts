import { beforeEach, describe, expect, it, vi } from "vitest";

import type { EditResult } from "../../generated/EditResult";
import type { SystemNode } from "../../generated/SystemNode";
import { run } from "../commands";
import { applyOp } from "./editorEdits";
import {
  addedNode,
  deferred,
  joinBoth,
  editor,
  openFixtureSave,
  withAddedSystems,
} from "../editorFixture";
import { loadGameData } from "../gameDataFixture";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useInspectorStore } from "../inspectorStore";
import { editResult, historyEntry } from "../fixture";
import { isolateSelected } from "./laneEdits";
import { nudgeSelection } from "./positionEdits";
import { canDelete, removeSystems } from "./removalEdits";
import { renameAddedSystem, rerollSystem } from "./systemAddEdits";
import { useToolStore } from "../toolStore";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { said } from "../../test/builders";
import { askedTexts, questions } from "../../test/questions";

const removeAddedSystems = mockedIpc.removeAddedSystems;

beforeEach(async () => {
  await openFixtureSave();
  await loadGameData();
});

describe("pressing Delete on a save", () => {
  const effects = { focusSearch: vi.fn(), browseInitializers: vi.fn() };

  it("deletes the one added system selected once confirmed", async () => {
    withAddedSystems();
    await editor().setSelection([7], "replace");
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({ delta: { systems: [], removed: [7], renumbered: [[7, null]] } }),
    );

    expect(canDelete(editor())).toBe(true);
    run("deleteSelection", false, effects);

    await until(() => expect(useGalaxyStore.getState().systems.has(7)).toBe(false));
    expect(questions).toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "RemoveSystem", system: 7 });
  });

  it("deletes the added systems of a mixed selection as the Actions button does, leaving the save's own", async () => {
    withAddedSystems();
    await editor().setSelection([0, 7], "replace");
    removeAddedSystems.mockResolvedValueOnce(editResult({ delta: { systems: [], removed: [7] } }));

    run("deleteSelection", false, effects);

    await until(() => expect(removeAddedSystems).toHaveBeenCalledWith([7]));
    expect(askedTexts()).toEqual(["Delete 1 added system?"]);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("offers nothing for a selection of the save's own systems", async () => {
    withAddedSystems();
    await editor().setSelection([0, 1], "replace");

    expect(canDelete(editor())).toBe(false);
  });
});

describe("deleting several added systems at once", () => {
  /** 6, 7 and 8 added; removing 6 and 8 moves 7 down to 6, as the core reports it. */
  function withThreeAdded(): SystemNode {
    const [, seven] = withAddedSystems();
    useGalaxyStore.getState().applyDelta({ systems: [addedNode(8, 30, -30)] });
    return seven;
  }

  function removedSixAndEight(seven: SystemNode): EditResult {
    return editResult({
      entry: historyEntry(4, said("Removed 2 systems (#6, #8) and 0 lanes; renumbered 7 to 6")),
      delta: {
        systems: [{ ...seven, id: 6 }],
        removed: [7, 8],
        renumbered: [
          [6, null],
          [8, null],
          [7, 6],
        ],
      },
    });
  }

  it("deletes them in one edit once confirmed and drops them from the selection and the inspector", async () => {
    const seven = withThreeAdded();
    await editor().setSelection([0, 6, 8], "replace");
    useInspectorStore.getState().setRoot({ ref: { kind: "system", id: 8 }, label: "Added 8" });
    removeAddedSystems.mockResolvedValueOnce(removedSixAndEight(seven));

    expect(await removeSystems([0, 6, 8])).toBe(true);

    expect(askedTexts()).toEqual(["Delete 2 added systems?"]);
    expect(removeAddedSystems).toHaveBeenCalledTimes(1);
    expect(removeAddedSystems).toHaveBeenCalledWith([6, 8]);
    const systems = useGalaxyStore.getState().systems;
    expect(systems.get(6)?.name).toEqual(seven.name);
    expect(systems.has(7) || systems.has(8)).toBe(false);
    expect(editor().selection).toEqual([0]);
    expect(useInspectorStore.getState().stack.map((e) => e.ref)).not.toContainEqual({
      kind: "system",
      id: 8,
    });
    await until(() => expect(editor().inspected?.system.id).toBe(0));
  });

  it("sends nothing without an added system among them, or when not confirmed", async () => {
    withThreeAdded();
    expect(await removeSystems([0, 3])).toBe(false);
    expect(questions).not.toHaveBeenCalled();

    questions.mockReturnValueOnce(null);
    expect(await removeSystems([6, 8])).toBe(false);
    expect(removeAddedSystems).not.toHaveBeenCalled();
  });

  it("sends the ids a delete queued ahead of it moved them to", async () => {
    const [, seven] = withAddedSystems();
    const eight = addedNode(8, 30, -30);
    useGalaxyStore.getState().applyDelta({ systems: [eight] });
    const removal = deferred<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(removal.promise);
    removeAddedSystems.mockResolvedValueOnce(editResult());

    const removing = applyOp({ type: "RemoveSystem", system: 6 });
    const bulk = removeSystems([7, 8]);
    removal.resolve(
      editResult({
        delta: {
          systems: [
            { ...seven, id: 6 },
            { ...eight, id: 7 },
          ],
          removed: [8],
          renumbered: [
            [6, null],
            [7, 6],
            [8, 7],
          ],
        },
      }),
    );
    await Promise.all([removing, bulk]);

    expect(removeAddedSystems).toHaveBeenCalledWith([6, 7]);
  });
});

describe("deleting added systems under symmetry", () => {
  beforeEach(() => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 2 } });
  });

  it("deletes the counterpart added this session too, counting it in the question", async () => {
    withAddedSystems();
    removeAddedSystems.mockResolvedValueOnce(editResult());

    expect(await removeSystems([6])).toBe(true);

    expect(askedTexts()).toEqual(["Delete 2 added systems?"]);
    expect(removeAddedSystems.mock.calls).toEqual([[[6, 7]]]);
    expect(useFileSessionStore.getState().notice).toBeNull();
  });

  it("never reaches a counterpart the save came with", async () => {
    const [, seven] = withAddedSystems();
    useGalaxyStore.getState().applyDelta({ systems: [{ ...seven, added: false }] });
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());

    expect(await removeSystems([6])).toBe(true);

    expect(removeAddedSystems).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp.mock.calls).toEqual([[{ type: "RemoveSystem", system: 6 }]]);
  });
});

describe("edits queued behind others", () => {
  /** Holds a delete of 6 in the queue; landing it moves 7 down to 6, as the core reports it. */
  function holdRemovalOfSix() {
    const removal = deferred<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(removal.promise).mockResolvedValueOnce(editResult());
    const removing = applyOp({ type: "RemoveSystem", system: 6 });
    const land = () =>
      removal.resolve(
        editResult({
          delta: {
            systems: [{ ...useGalaxyStore.getState().systems.get(7)!, id: 6 }],
            removed: [7],
            renumbered: [
              [6, null],
              [7, 6],
            ],
          },
        }),
      );
    return { removing, land };
  }

  const lastSent = () => mockedIpc.applyOp.mock.calls[mockedIpc.applyOp.mock.calls.length - 1][0];

  it("send a delete of one system to the id a delete ahead of it moved the system to", async () => {
    withAddedSystems();
    const { removing, land } = holdRemovalOfSix();
    const deleting = removeSystems([7]);
    land();
    await Promise.all([removing, deleting]);

    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(2);
    expect(lastSent()).toEqual({ type: "RemoveSystem", system: 6 });
  });

  it("nudge the selection where a delete ahead of it moved it", async () => {
    withAddedSystems();
    await editor().setSelection([7], "replace");
    const { removing, land } = holdRemovalOfSix();
    const nudging = nudgeSelection(1, 0);
    land();
    await Promise.all([removing, nudging]);

    expect(lastSent()).toEqual({ type: "MoveSystem", system: 6, x: 51, y: 20 });
  });

  it("work out a lane edit on the selection where a delete ahead of it moved it", async () => {
    withAddedSystems();
    joinBoth("lanes", [7, 3]);
    await editor().setSelection([7], "replace");
    const { removing, land } = holdRemovalOfSix();
    const isolating = isolateSelected();
    land();
    await Promise.all([removing, isolating]);

    expect(lastSent()).toEqual({ type: "IsolateSystems", systems: [6] });
  });

  it("send a reroll to the id a delete ahead of it moved the system to", async () => {
    const [, seven] = withAddedSystems();
    const removal = deferred<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(removal.promise);
    mockedIpc.rerollSystem.mockResolvedValueOnce(editResult());

    const removing = applyOp({ type: "RemoveSystem", system: 6 });
    const rolling = rerollSystem(7);
    removal.resolve(
      editResult({
        delta: {
          systems: [{ ...seven, id: 6 }],
          removed: [7],
          renumbered: [
            [6, null],
            [7, 6],
          ],
        },
      }),
    );
    await Promise.all([removing, rolling]);

    expect(mockedIpc.rerollSystem).toHaveBeenCalledTimes(1);
    expect(mockedIpc.rerollSystem.mock.calls[0][0]).toBe(6);
  });

  it("send nothing for a system a delete ahead of them removed", async () => {
    withAddedSystems();
    mockedIpc.applyOp
      .mockResolvedValueOnce(
        editResult({ delta: { systems: [], removed: [7], renumbered: [[7, null]] } }),
      )
      .mockResolvedValueOnce(editResult());

    const removing = applyOp({ type: "RemoveSystem", system: 7 });
    const rolling = rerollSystem(7);
    const renaming = renameAddedSystem(7, "Dorellion");

    expect(await Promise.all([removing, rolling, renaming])).toEqual([true, false, false]);
    expect(mockedIpc.rerollSystem).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("roll a reroll behind a class pick after it, leaving the build to the core", async () => {
    const [six] = withAddedSystems();
    const pick = deferred<EditResult>();
    mockedIpc.rerollSystem.mockReturnValueOnce(pick.promise).mockResolvedValueOnce(editResult());

    const picking = rerollSystem(6, "sc_m");
    const rolling = rerollSystem(6);
    pick.resolve(editResult({ delta: { systems: [{ ...six, star_class: "sc_m" }] } }));
    await Promise.all([picking, rolling]);

    expect(mockedIpc.rerollSystem.mock.calls.map(([id, , pick]) => [id, pick])).toEqual([
      [6, { kind: "class", star_class: "sc_m" }],
      [6, { kind: "same" }],
    ]);
  });
});
