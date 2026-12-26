import { beforeEach, describe, expect, it } from "vitest";

import type { EditResult } from "../../generated/EditResult";
import { editor, openFixtureSave, openFixtureScenario } from "../editorFixture";
import { useGalaxyStore } from "../galaxyStore";
import { SYSTEMS, editResult } from "../fixture";
import {
  flattenSelected,
  nudgeSelection,
  setSelectedHeights,
  setSystemHeight,
} from "./positionEdits";
import { DEFAULT_SYSTEM_HEIGHT } from "../../generated/constants";
import { mockedIpc } from "../../test/ipc";
import { flush } from "../../test/flush";

beforeEach(() => openFixtureScenario());

describe("system heights", () => {
  /** Systems 0, 1 and 2 of the save: flat with no height key, 50 above the plane, 20 below it. */
  async function withHeights(): Promise<void> {
    await openFixtureSave();
    useGalaxyStore.getState().applyDelta({
      systems: [
        SYSTEMS[0],
        { ...SYSTEMS[1], height: DEFAULT_SYSTEM_HEIGHT + 50 },
        { ...SYSTEMS[2], height: DEFAULT_SYSTEM_HEIGHT - 20 },
      ],
    });
    await editor().setSelection([0, 1, 2], "replace");
  }

  /** The heights the one op sent wrote, as `[id, absolute height]` pairs. */
  function sentHeights(): Array<[number, number]> {
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    const op = mockedIpc.applyOp.mock.calls[0][0];
    if (op.type !== "SetSystemHeights") throw new Error(`sent ${op.type}`);
    return op.heights.map((h): [number, number] => [h.system, h.height ?? Number.NaN]);
  }

  function expectHeights(expected: Array<[number, number]>): void {
    const sent = sentHeights();
    expect(sent.map(([id]) => id)).toEqual(expected.map(([id]) => id));
    sent.forEach(([, height], i) => expect(height).toBeCloseTo(expected[i][1], 5));
  }

  beforeEach(withHeights);

  it.each([
    ["to a shown height, written absolute", 0, 30, DEFAULT_SYSTEM_HEIGHT + 30],
    ["back on the plane with the game's default height", 1, 0, DEFAULT_SYSTEM_HEIGHT],
  ])("sets one system %s", async (_case, id, shown, written) => {
    await setSystemHeight(id, shown);
    expectHeights([[id, written]]);
  });

  it("sends nothing for a height a system already has", async () => {
    expect(await setSystemHeight(0, 0)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("sets every selected system to one height in one op, leaving out the ones already there", async () => {
    await setSelectedHeights("set", 50);
    expectHeights([
      [0, DEFAULT_SYSTEM_HEIGHT + 50],
      [2, DEFAULT_SYSTEM_HEIGHT + 50],
    ]);
  });

  it("raises and lowers each selected system from its own height, a missing one from flat", async () => {
    await setSelectedHeights("raise", 10);
    expectHeights([
      [0, DEFAULT_SYSTEM_HEIGHT + 10],
      [1, DEFAULT_SYSTEM_HEIGHT + 60],
      [2, DEFAULT_SYSTEM_HEIGHT - 10],
    ]);

    await withHeights();
    await setSelectedHeights("lower", 5);
    expectHeights([
      [0, DEFAULT_SYSTEM_HEIGHT - 5],
      [1, DEFAULT_SYSTEM_HEIGHT + 45],
      [2, DEFAULT_SYSTEM_HEIGHT - 25],
    ]);
  });

  it("flattens only the selected systems off the plane, in one op", async () => {
    await flattenSelected();
    expectHeights([
      [1, DEFAULT_SYSTEM_HEIGHT],
      [2, DEFAULT_SYSTEM_HEIGHT],
    ]);

    await withHeights();
    await editor().setSelection([0], "replace");
    expect(await flattenSelected()).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});

describe("nudge", () => {
  beforeEach(async () => {
    await openFixtureSave();
    mockedIpc.applyOp.mockResolvedValue(editResult());
  });

  it("moves a single selected system with MoveSystem and several with one MoveSystems", async () => {
    await editor().select(2);
    await nudgeSelection(-1, 10);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "MoveSystem", system: 2, x: 19, y: 20 });

    mockedIpc.applyOp.mockClear();
    await editor().setSelection([0, 5], "replace");
    await nudgeSelection(1, -1);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "MoveSystems",
      moves: [
        { system: 0, x: 1, y: -1 },
        { system: 5, x: -39, y: 39 },
      ],
    });
  });

  it("moves on from where the last nudge left the system when a second press comes before it lands", async () => {
    await editor().select(2);
    let land: (result: EditResult) => void = () => undefined;
    mockedIpc.applyOp.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const first = nudgeSelection(-1, 10);
    const second = nudgeSelection(-1, 10);
    await flush();

    land(editResult({ delta: { systems: [{ ...SYSTEMS[2], x: 19, y: 20 }] } }));
    await Promise.all([first, second]);

    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "MoveSystem", system: 2, x: 19, y: 20 },
      { type: "MoveSystem", system: 2, x: 18, y: 30 },
    ]);
  });

  it("does nothing with no selection or a lane selected", async () => {
    await nudgeSelection(1, 0);
    editor().selectLane({ a: 0, b: 1 });
    await nudgeSelection(1, 0);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });
});
