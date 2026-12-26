import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EditResult } from "../generated/EditResult";
import type { SaveReply } from "../generated/SaveReply";
import type { SystemDetails } from "../generated/SystemDetails";
import { detail, orbitSystem, planetSummary, systemDetails } from "../test/builders";
import { flush } from "../test/flush";
import { mockedIpc } from "../test/ipc";
import { askedTitles, questions } from "../test/questions";
import { later, until } from "../test/wait";
import { closeWindow } from "./app/closeWindow";
import { confirmDeletion, onlyWay } from "./confirmDeletion";
import { useDetailsStore } from "./detailsStore";
import { applyOp, undoStepsTo } from "./editor/editorEdits";
import { useEditorStore } from "./editorStore";
import { giveSystem } from "./empires/systemHandover";
import { OPEN_RESULT, countryNode, editResult, name, orbitClasses, saveResult } from "./fixture";
import { applyGeometry } from "./galaxy/systemGeometry";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useQuestionStore } from "./questionStore";
import { resetSession, session, withIssues } from "./sessionFixture";

const TITLE = "Save your changes to 2206.11.16.sav?";
const SOL = 0;
const destroy = vi.fn<() => Promise<void>>();

/** Moves planet 5 of Sol in the system view. */
const turn = (angle: number) =>
  applyGeometry({ kind: "move", system: SOL, body: 5, radius: 110, angle });
const move = () => applyOp({ type: "MoveSystem", system: 0, x: 2, y: 2 });
const sent = () => mockedIpc.applyOp.mock.calls.map(([op]) => op.type);

beforeEach(async () => {
  resetSession();
  destroy.mockReset();
  destroy.mockResolvedValue();
  mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
  await session().openSave(OPEN_RESULT.path);
  withIssues([]);
  useDetailsStore.setState({ details: new Map([[SOL, orbitSystem({ id: SOL })]]) });
  useGameDataStore.setState({ planetClasses: orbitClasses() });
  mockedIpc.applyOp.mockResolvedValue(editResult({ details_stale: [SOL] }));
  mockedIpc.getSystemDetails.mockResolvedValue([orbitSystem({ id: SOL })]);
  questions.mockReset();
  questions.mockReturnValue(null);
});

describe("edits in the system view", () => {
  it("are all in the file saved before the window closes", async () => {
    const order: string[] = [];
    mockedIpc.applyOp.mockImplementation(async () => {
      order.push("move");
      return editResult({ details_stale: [SOL] });
    });
    mockedIpc.save.mockImplementation(async () => {
      order.push("save");
      return saveResult({ dirty: false });
    });
    const moves = [turn(90), turn(100)];
    await until(() => expect(order).toEqual(["move"]));
    const saving = session().save();
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());
    await closeWindow(destroy);
    await saving;
    expect(await Promise.all(moves)).toEqual([true, true]);
    expect(order).toEqual(["move", "move", "save"]);
    expect(destroy).toHaveBeenCalledOnce();
    expect(questions).not.toHaveBeenCalled();
  });

  it("are asked about when the last of them is made after a save was written", async () => {
    const write = later<SaveReply>();
    mockedIpc.save.mockReturnValueOnce(write.promise);
    const first = turn(90);
    const saving = session().save();
    await until(() => expect(mockedIpc.save).toHaveBeenCalled());
    const second = turn(100);
    const closing = closeWindow(destroy);
    await flush();
    write.land(saveResult({ dirty: false }));
    await Promise.all([first, second, saving, closing]);
    expect(sent()).toEqual(["MoveBody", "MoveBody"]);
    expect(askedTitles()).toEqual([TITLE]);
    expect(destroy).not.toHaveBeenCalled();
  });

  it("leave nothing to wait for once the last has landed", async () => {
    mockedIpc.getSystemDetails.mockReturnValue(later<SystemDetails[]>().promise);
    questions.mockReturnValue("discard");
    void turn(90);
    const started = Date.now();
    await closeWindow(destroy);
    expect(Date.now() - started).toBeLessThan(1000);
    expect(askedTitles()).toEqual([TITLE]);
    expect(destroy).toHaveBeenCalledOnce();
  });
});

describe("a system given away without a question", () => {
  beforeEach(() => {
    const { systems } = useGalaxyStore.getState();
    useGalaxyStore.setState({
      systems: new Map(systems).set(2, { ...systems.get(2)!, owner: 3 }),
      countries: new Map([[3, countryNode({ id: 3, name: name("Blorg"), colony_count: 2 })]]),
    });
  });

  it("is asked about by a close pressed while its colonies are read", async () => {
    const read = later<SystemDetails[]>();
    mockedIpc.getSystemDetails.mockReturnValueOnce(read.promise);
    const giving = giveSystem(2, 1);
    await until(() => expect(mockedIpc.getSystemDetails).toHaveBeenCalled());
    const closing = closeWindow(destroy);
    await flush();
    expect(destroy).not.toHaveBeenCalled();
    read.land([
      systemDetails({ id: 2, planets: [planetSummary({ id: 1, colonised: true, owner: 3 })] }),
    ]);
    expect(await giving).toBe(true);
    await closing;
    expect(askedTitles()).toEqual([TITLE]);
    expect(destroy).not.toHaveBeenCalled();
  });

  it("goes before an edit asked for after it", async () => {
    const both = [giveSystem(2, 1), move()];
    await Promise.all(both);
    expect(sent()).toEqual(["SetSystemOwner", "MoveSystem"]);
  });
});

describe("undoing several steps at once", () => {
  /** The history with `n` steps to undo. */
  const history = (n: number) => ({
    undo: Array.from({ length: n }, (_, i) => ({ seq: i + 1, description: detail(`step ${i}`) })),
    redo: [],
  });

  /** Three steps done, the file saved after the second of them. */
  async function steps(): Promise<void> {
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ history: history(3), dirty: true }));
    await move();
    let left = 3;
    mockedIpc.undo.mockImplementation(async () => {
      left--;
      return editResult({ history: history(left), dirty: left !== 2 });
    });
  }

  it("is all done before a close looks for unsaved changes", async () => {
    await steps();
    const undoing = undoStepsTo(0);
    await closeWindow(destroy);
    await undoing;
    expect(mockedIpc.undo).toHaveBeenCalledTimes(3);
    expect(useEditorStore.getState().history.undo).toEqual([]);
    expect(askedTitles()).toEqual([TITLE]);
    expect(destroy).not.toHaveBeenCalled();
  });

  it("is all in the file a save writes, and comes before a later edit", async () => {
    await steps();
    const undoing = undoStepsTo(0);
    let undone = 0;
    mockedIpc.save.mockImplementationOnce(async () => {
      undone = mockedIpc.undo.mock.calls.length;
      return saveResult({ dirty: false });
    });
    mockedIpc.applyOp.mockClear();
    let before = 0;
    mockedIpc.applyOp.mockImplementationOnce(async () => {
      before = mockedIpc.undo.mock.calls.length;
      return editResult();
    });
    await Promise.all([undoing, move(), session().save()]);
    expect([before, undone]).toEqual([3, 3]);
  });
});

it("asks about a deletion agreed to while a refused edit was still on its way", async () => {
  const refused = later<EditResult>();
  let up = false;
  questions.mockImplementation(({ title }) => {
    if (title !== "Delete Kel?") return null;
    up = true;
    return undefined;
  });
  const deleting = confirmDeletion({
    name: "Kel",
    read: () => Promise.resolve(),
    question: () => ({ title: "Delete Kel?", text: [] }),
    answers: onlyWay("Delete"),
    apply: () => applyOp({ type: "RemoveSystem", system: 1 }),
    gone: () => ({}),
  });
  await until(() => expect(up).toBe(true));
  mockedIpc.applyOp.mockImplementationOnce(async () => {
    await refused.promise;
    throw { kind: "op", message: detail("a refusal") };
  });
  void move();
  useQuestionStore.getState().answer("yes");
  const closing = closeWindow(destroy);
  await flush();
  refused.land(editResult());
  expect(await deleting).toBe(true);
  await closing;
  expect(sent()).toEqual(["MoveSystem", "RemoveSystem"]);
  expect(askedTitles()).toEqual(["Delete Kel?", TITLE]);
  expect(destroy).not.toHaveBeenCalled();
});
