import { beforeEach, describe, expect, it } from "vitest";

import { VANILLA_SYSTEM_RADII } from "../generated/constants";
import { detail, fleetSummary, systemDetails } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { openFixtureSave, sessionError } from "./editorFixture";
import { editResult } from "./fixture";
import { deleteFleets, moveFleetsToSystem, moveFleetToSystem } from "./fleetEdits";
import { msg } from "../lib/i18n";
import { askedTexts } from "../test/questions";
import { fleetEntry, useInspectorStore } from "./inspectorStore";
import { useSceneStore } from "./sceneStore";

const SOL = 0;
const CENTAURI = 1;
const DRAKE = 21;

/** Answers for Sol, its fleet at `at`, and for Alpha Centauri with `innerRadius`. */
function arm(at: [number, number], innerRadius: number | null): void {
  mockedIpc.getSystemDetails.mockResolvedValue([
    systemDetails({ id: SOL, fleets_present: [fleetSummary({ id: DRAKE, at })] }),
    systemDetails({ id: CENTAURI, inner_radius: innerRadius }),
  ]);
}

const refs = () => useInspectorStore.getState().stack.map((e) => e.ref);
const move = () => moveFleetToSystem(DRAKE, "Ether Drake", SOL, CENTAURI);

beforeEach(async () => {
  await openFixtureSave();
  mockedIpc.applyOp.mockResolvedValue(editResult());
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: SOL }, label: "Sol" }, fleetEntry(DRAKE, "Ether Drake")],
  });
});

describe("moving a fleet to another system", () => {
  it.each([
    { name: "keeps its point about the centre", innerRadius: 400, at: [0, 250] },
    { name: "stands at the inner radius of a smaller system", innerRadius: 100, at: [0, 100] },
    {
      name: "keeps its point where the system has no inner radius",
      innerRadius: null,
      at: [0, 250],
    },
  ])("$name", async ({ innerRadius, at }) => {
    arm([0, 250], innerRadius);
    expect(await move()).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "MoveFleet",
      fleet: DRAKE,
      system: CENTAURI,
      at,
    });
  });

  it.each([
    { innerRadius: 400, x: 400 },
    { innerRadius: null, x: VANILLA_SYSTEM_RADII.min_inner },
  ])("stands at an inner radius of $innerRadius out of hyperspace", async ({ innerRadius, x }) => {
    arm([0, 250], innerRadius);
    expect(await moveFleetToSystem(DRAKE, "Ether Drake", null, CENTAURI)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "MoveFleet",
      fleet: DRAKE,
      system: CENTAURI,
      at: [x, 0],
    });
  });

  it("keeps its page open on the galaxy map", async () => {
    arm([0, 250], 400);
    await move();
    expect(useSceneStore.getState().scene).toEqual({ kind: "galaxy" });
    expect(refs()).toEqual([
      { kind: "system", id: SOL },
      { kind: "fleet", id: DRAKE },
    ]);
  });

  it("takes an open system view to its new system, with its page above that one's", async () => {
    arm([0, 250], 400);
    useSceneStore.getState().enterSystem(SOL);
    await move();
    expect(useSceneStore.getState().scene).toEqual({ kind: "system", id: CENTAURI });
    expect(refs()).toEqual([
      { kind: "system", id: CENTAURI },
      { kind: "fleet", id: DRAKE },
    ]);
  });

  it("stays where it was when the core refuses, and says why", async () => {
    arm([0, 250], 400);
    mockedIpc.applyOp.mockRejectedValueOnce({ kind: "op", message: detail("a refusal") });
    useSceneStore.getState().enterSystem(SOL);
    expect(await move()).toBe(false);
    expect(sessionError()).toBe("a refusal");
    expect(useSceneStore.getState().scene).toEqual({ kind: "system", id: SOL });
  });
});

describe("several fleets at once", () => {
  it("moves them to a system in one edit, and shows them selected there", async () => {
    mockedIpc.getSystemDetails.mockResolvedValue([
      systemDetails({
        id: SOL,
        fleets_present: [
          fleetSummary({ id: DRAKE, at: [0, 250] }),
          fleetSummary({ id: 22, at: [30, 40] }),
          fleetSummary({ id: 23, at: [1, 1] }),
        ],
      }),
      systemDetails({ id: CENTAURI, inner_radius: 100 }),
    ]);
    useSceneStore.getState().enterSystem(SOL);
    expect(await moveFleetsToSystem([DRAKE, 22], SOL, CENTAURI)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({
        type: "Batch",
        ops: [
          { type: "MoveFleet", fleet: DRAKE, system: CENTAURI, at: [0, 100] },
          { type: "MoveFleet", fleet: 22, system: CENTAURI, at: [30, 40] },
        ],
      }),
    );
    expect(useSceneStore.getState()).toMatchObject({
      scene: { kind: "system", id: CENTAURI },
      fleetSelection: { system: CENTAURI, ids: [DRAKE, 22] },
    });
  });

  it("asks once before deleting them in one edit", async () => {
    mockedIpc.describeOp.mockResolvedValue(msg("ops.deleted", { what: "Ether Drake" }));
    expect(await deleteFleets([DRAKE, 22])).toBe(true);
    expect(askedTexts()).toEqual([
      "Delete 2 fleets? Their ships go with them, and any armies and leaders aboard.",
    ]);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({
        ops: [
          { type: "DeleteFleet", fleet: DRAKE },
          { type: "DeleteFleet", fleet: 22 },
        ],
      }),
    );
  });
});
