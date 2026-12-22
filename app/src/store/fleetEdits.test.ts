import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { VANILLA_SYSTEM_RADII } from "../generated/constants";
import { detail, fleetSummary, systemDetails } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { openFixtureSave, sessionError } from "./editorFixture";
import { editResult } from "./fixture";
import { moveFleetToSystem } from "./fleetEdits";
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
