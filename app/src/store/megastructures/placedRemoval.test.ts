import { beforeEach, describe, expect, it, vi } from "vitest";

import type { AmbientObject } from "../../generated/AmbientObject";
import type { EditResult } from "../../generated/EditResult";
import {
  megastructureSummary,
  rowOrigin,
  structureSpawn,
  systemDetails,
} from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { systemSpawn } from "../../test/spawn";
import { bindStores } from "../bindStores";
import { useDetailsStore } from "../detailsStore";
import { openFixtureScenario } from "../editorFixture";
import { editResult } from "../fixture";
import { useInspectorStore } from "../inspectorStore";
import { removeRuin } from "./megastructureRemoval";
import { removeAmbientObject } from "./placedRemoval";
import { applyOp } from "../editor/editorEdits";
import { flush } from "../../test/flush";
import { later } from "../../test/wait";
import { askedTexts, goOn, questions } from "../../test/questions";

bindStores();

const SYS = 2;
const OBJECT = 0x6000_0081;
const labels = () => useInspectorStore.getState().stack.map((e) => e.label);

/** The inspector on Kel, with the page of each of `ids` above it. */
function pages(...ids: number[]): void {
  useInspectorStore.setState({
    stack: [
      { ref: { kind: "system", id: SYS }, label: "Kel" },
      ...ids.map((id) => ({
        ref: { kind: "ambient_object", system: SYS, id } as const,
        label: `Object ${id}`,
      })),
    ],
  });
}

beforeEach(async () => {
  vi.clearAllMocks();
  await openFixtureScenario();
  const object = (id: number | null): AmbientObject => ({
    kind: "derelict_ship_object",
    place: id === null ? { place: "random" } : { place: "point", x: 0, y: 30 },
    origin: rowOrigin(id),
  });
  const ambient_objects = [null, OBJECT - 1, OBJECT, OBJECT + 1].map(object);
  useDetailsStore.setState({
    details: new Map([[SYS, systemDetails({ id: SYS, spawn: systemSpawn({ ambient_objects }) })]]),
  });
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

describe("deleting an ambient object", () => {
  it("asks, then takes it out with RemoveAmbientObject and closes its page", async () => {
    questions.mockImplementation(goOn);
    pages(OBJECT);
    expect(await removeAmbientObject(OBJECT, "Derelict Ship", null)).toBe(true);
    expect(askedTexts()).toEqual(["Delete Derelict Ship? It is removed from the scenario."]);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "RemoveAmbientObject",
      ambient_object: OBJECT,
    });
    expect(labels()).toEqual(["Kel"]);
  });

  it("closes the page of every later object of the system, whose ids move down, and keeps an earlier one's", async () => {
    questions.mockImplementation(goOn);
    pages(OBJECT + 1);
    expect(await removeAmbientObject(OBJECT, "Derelict Ship", SYS)).toBe(true);
    expect(labels()).toEqual(["Kel"]);

    pages(OBJECT - 1);
    expect(await removeAmbientObject(OBJECT, "Derelict Ship", SYS)).toBe(true);
    expect(labels()).toEqual(["Kel", `Object ${OBJECT - 1}`]);
  });

  it("leaves it when the player says no", async () => {
    questions.mockReturnValue(null);
    expect(await removeAmbientObject(OBJECT, "Derelict Ship", SYS)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});

describe("deleting a ruin or an ambient object while an edit is landing", () => {
  const RUIN = 0x5800_0081;
  const object = (kind: string, i: number, x: number): AmbientObject => ({
    kind,
    place: { place: "point", x, y: 30 },
    origin: rowOrigin(OBJECT + i),
  });
  const ruin = (kind: string, i: number, x: number) =>
    megastructureSummary({
      id: RUIN + i,
      kind,
      at: [x, 0],
      spawn: structureSpawn(rowOrigin(RUIN + i)),
    });
  /** The system with a row of its own block for each [what, where], as objects and as ruins. */
  const holding = (rows: [string, number][]) =>
    systemDetails({
      id: SYS,
      megastructures: rows.map(([kind, x], i) => ruin(kind, i, x)),
      spawn: systemSpawn({ ambient_objects: rows.map(([kind, x], i) => object(kind, i, x)) }),
    });

  const ROWS: Record<string, { run: () => Promise<boolean>; op: object }> = {
    "an ambient object": {
      run: () => removeAmbientObject(OBJECT + 1, "B", SYS),
      op: { type: "RemoveAmbientObject", ambient_object: OBJECT + 1 },
    },
    "a ruin": {
      run: () => removeRuin(RUIN + 1, "B", SYS),
      op: { type: "RemoveMegastructure", megastructure: RUIN + 1 },
    },
  };

  /** Presses Delete on the second of A, B and C while an edit that leaves `after` lands. */
  async function deletedOver(run: () => Promise<boolean>, after: [string, number][]) {
    questions.mockImplementation(goOn);
    const before = holding([
      ["a", 0],
      ["b", 1],
      ["b", 2],
    ]);
    useDetailsStore.setState({ details: new Map([[SYS, before]]) });
    mockedIpc.getSystemDetails.mockResolvedValue([holding(after)]);
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    const deleting = run();
    await flush();
    landed.land(editResult({ details_stale: [SYS] }));
    await editing;
    return deleting;
  }

  const LEFT: [string, [string, number][], boolean][] = [
    [
      "another was added",
      [
        ["a", 0],
        ["b", 1],
        ["b", 2],
        ["d", 3],
      ],
      true,
    ],
    [
      "it was moved",
      [
        ["a", 0],
        ["b", 9],
        ["b", 2],
      ],
      true,
    ],
    [
      "another was moved",
      [
        ["a", 5],
        ["b", 1],
        ["b", 2],
      ],
      true,
    ],
    [
      "the one before it went",
      [
        ["b", 1],
        ["b", 2],
      ],
      false,
    ],
    [
      "the one before it went and another was added",
      [
        ["b", 1],
        ["b", 2],
        ["d", 3],
      ],
      false,
    ],
    [
      "it went",
      [
        ["a", 0],
        ["b", 2],
      ],
      false,
    ],
    ["it and all after it went", [["a", 0]], false],
  ];

  describe.each(Object.keys(ROWS))("%s", (what) => {
    it.each(LEFT)("when %s", async (_, after, gone) => {
      const { run, op } = ROWS[what];
      expect(await deletedOver(run, after)).toBe(gone);
      expect(questions).toHaveBeenCalledTimes(gone ? 1 : 0);
      expect(mockedIpc.applyOp).toHaveBeenCalledTimes(gone ? 2 : 1);
      if (gone) expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op);
    });
  });
});

describe("the pages of a scenario's placed rows after an edit", () => {
  const RUIN = 0x5800_0081;
  const object = (kind: string, id: number): AmbientObject => ({
    kind,
    place: { place: "point", x: id - OBJECT, y: 30 },
    origin: rowOrigin(id),
  });
  const ruin = (kind: string, id: number) =>
    megastructureSummary({ id, kind, at: [id - RUIN, 0], spawn: structureSpawn(rowOrigin(id)) });

  /** The system's details as an edit leaves them: its ambient objects and ruins, in block order. */
  function landed(objects: string[], ruins: string[]): void {
    const details = systemDetails({
      id: SYS,
      megastructures: ruins.map((kind, i) => ruin(kind, RUIN + i)),
      spawn: systemSpawn({ ambient_objects: objects.map((kind, i) => object(kind, OBJECT + i)) }),
    });
    useDetailsStore.setState({ details: new Map([[SYS, details]]) });
  }

  function onPages(): void {
    useInspectorStore.setState({
      stack: [
        { ref: { kind: "system", id: SYS }, label: "Kel" },
        { ref: { kind: "ambient_object", system: SYS, id: OBJECT + 1 }, label: "Object" },
        { ref: { kind: "megastructure", id: RUIN + 1 }, label: "Ruin" },
      ],
    });
  }

  it("closes the page whose id an undone deletion gave to another row, for objects and ruins alike", () => {
    landed(["a", "c"], ["dyson", "gateway"]);
    useInspectorStore.setState({
      stack: [
        { ref: { kind: "system", id: SYS }, label: "Kel" },
        { ref: { kind: "megastructure", id: RUIN + 1 }, label: "Ruin" },
      ],
    });
    landed(["a", "c"], ["dyson", "assembly", "gateway"]);
    expect(labels()).toEqual(["Kel"]);

    useInspectorStore.setState({
      stack: [
        { ref: { kind: "system", id: SYS }, label: "Kel" },
        { ref: { kind: "ambient_object", system: SYS, id: OBJECT + 1 }, label: "Object" },
      ],
    });
    landed(["a", "b", "c"], ["dyson", "assembly", "gateway"]);
    expect(labels()).toEqual(["Kel"]);
  });

  it("keeps the pages when an add appends a row, or a move leaves the count as it was", () => {
    landed(["a", "c"], ["dyson", "gateway"]);
    onPages();
    landed(["a", "c", "d"], ["dyson", "gateway", "assembly"]);
    expect(labels()).toEqual(["Kel", "Object", "Ruin"]);

    const moved = useDetailsStore.getState().details.get(SYS)!;
    const objects = moved.spawn!.ambient_objects.map((o) => ({
      ...o,
      place: { place: "point", x: 99, y: 99 } as const,
    }));
    useDetailsStore.setState({
      details: new Map([[SYS, { ...moved, spawn: { ...moved.spawn!, ambient_objects: objects } }]]),
    });
    expect(labels()).toEqual(["Kel", "Object", "Ruin"]);
  });
});
