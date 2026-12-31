import { beforeEach, describe, expect, it } from "vitest";

import type { Op } from "../../generated/Op";
import type { SystemMove } from "../../generated/SystemMove";
import type { SystemNode } from "../../generated/SystemNode";
import { seeded } from "../../lib/random";
import { SpatialGrid } from "../../lib/spatialGrid";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { openFixtureScenario } from "../editorFixture";
import { editResult, node } from "../fixture";
import { useGalaxyStore } from "../galaxyStore";
import { useToolStore } from "../toolStore";
import { placePendingShape } from "./shapeEdits";
import { shapePreview } from "./shapePreview";

const COUNT = 30;
const IDS = Array.from({ length: COUNT }, (_, i) => i);
const tools = () => useToolStore.getState();
const shown = () => shapePreview()!.arranged!;
const systemsOf = (moves: readonly SystemMove[]) => moves.map((m) => m.system);

/** A galaxy of `COUNT` systems scattered about, each joined to the next in a path none of them stands along. */
function tangled(): Map<number, SystemNode> {
  const r = seeded(11);
  return new Map(
    IDS.map((id) => {
      const lanes = [id - 1, id + 1]
        .filter((to) => IDS.includes(to))
        .map((to): [number, number] => [to, 1]);
      const at = { x: r() * 300 - 150, y: r() * 300 - 150 };
      return [id, node(id, "", at.x, at.y, "sc_g", lanes)];
    }),
  );
}

/** Waits until the systems have settled into the shape as it is now. */
async function settle(): Promise<void> {
  const before = tools().settledSeats;
  await until(() => expect(tools().settledSeats).not.toBe(before));
}

/** The moves the one edit sent. */
function sentMoves(): SystemMove[] {
  expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  const [[op]] = mockedIpc.applyOp.mock.calls;
  if (op.type !== "Batch") throw new Error(`sent ${op.type}`);
  return op.ops.find((o): o is Extract<Op, { type: "MoveSystems" }> => o.type === "MoveSystems")!
    .moves;
}

beforeEach(async () => {
  await openFixtureScenario();
  mockedIpc.applyOp.mockImplementation(async () => editResult());
  const systems = tangled();
  const grid = new SpatialGrid();
  grid.build(systems.values());
  useGalaxyStore.setState({ systems, grid });
  expect(tools().startArrange(IDS, { x: 0, y: 0 })).toBe(true);
  tools().setArrangeTogether(true);
});

describe("keeping linked systems together", () => {
  it("tangles fewer lanes than the nearest points do, and fewer again once settled", async () => {
    tools().setArrangeSwap(false);
    const live = shown();
    await settle();
    const settled = shown();
    tools().setArrangeTogether(false);
    const nearest = shown();
    expect(live.crossing.length).toBeLessThan(nearest.crossing.length);
    expect(settled.crossing.length).toBeLessThanOrEqual(live.crossing.length);
  });

  it("holds every system to its place on the shape while the shape is moved", async () => {
    shapePreview();
    await settle();
    const before = systemsOf(shown().moves);
    const { shape } = tools().pendingShape!;
    for (const x of [10, 25, 40]) {
      tools().moveShape(shape, { x, y: -x });
      expect(systemsOf(shown().moves)).toEqual(before);
    }
  });

  it("places what is shown, whether the systems have settled or not", async () => {
    const { shape } = tools().pendingShape!;
    shapePreview();
    await settle();
    tools().moveShape(shape, { x: 30, y: 5 });
    tools().setShapeSize(260);
    const dragged = shown().moves;
    expect(await placePendingShape()).toBe(true);
    expect(sentMoves()).toEqual(dragged);

    mockedIpc.applyOp.mockClear();
    expect(tools().startArrange(IDS, { x: 0, y: 0 })).toBe(true);
    shapePreview();
    await settle();
    const settled = shown().moves;
    expect(await placePendingShape()).toBe(true);
    expect(sentMoves()).toEqual(settled);
  });

  it("starts each Arrange afresh", async () => {
    const first = shown().moves;
    await settle();
    expect(shown().moves).not.toEqual(first);
    tools().dropShape();
    tools().startArrange(IDS, { x: 0, y: 0 });
    expect(shown().moves).toEqual(first);
  });

  it("settles nothing once the shape is gone or the setting is off", async () => {
    const before = tools().settledSeats;
    tools().setArrangeTogether(false);
    await new Promise((resolve) => setTimeout(resolve, 250));
    await flush();
    expect(tools().settledSeats).toBe(before);
  });
});
