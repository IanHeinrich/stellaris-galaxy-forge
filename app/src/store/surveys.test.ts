import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Op } from "../generated/Op";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { said } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { editor, openFixtureSave, withAddedSystems } from "./editorFixture";
import { editResult, historyEntry } from "./fixture";
import { revealSystems, surveySystems } from "./surveys";

const EMPIRE = 0;

beforeEach(openFixtureSave);

/** Queues the removal of system 6, which moves 7 down to 6 as the core reports it. */
function removeSix(): Promise<boolean> {
  const [, seven] = withAddedSystems();
  mockedIpc.applyOp.mockResolvedValueOnce(
    editResult({
      entry: historyEntry(3, said("Removed Added 6 (#6); renumbered 7 to 6")),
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
  return editor().applyOp({ type: "RemoveSystem", system: 6 });
}

describe("an edit to systems picked before a queued removal renumbers them", () => {
  it("surveys those left under the ids they have now", async () => {
    const op: Op = { type: "SetSurveyedBodies", country: EMPIRE, bodies: [1], surveyed: true };
    mockedIpc.surveyOp.mockResolvedValue(op);
    const removed = removeSix();
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    const surveyed = surveySystems(EMPIRE, [6, 7, 1], true);
    expect(await removed).toBe(true);
    expect(await surveyed).toBe(true);
    expect(mockedIpc.surveyOp).toHaveBeenCalledExactlyOnceWith(EMPIRE, [6, 1], true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op);
  });

  it("reveals those left under the ids they have now", async () => {
    const removed = removeSix();
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    const revealed = revealSystems(EMPIRE, [6, 7]);
    await removed;
    expect(await revealed).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddVisitedSystem",
      country: EMPIRE,
      system: 6,
    });
  });

  it("sends nothing when none is left", async () => {
    mockedIpc.applyOp.mockClear();
    mockedIpc.surveyOp.mockClear();
    const removed = removeSix();
    const edits = [surveySystems(EMPIRE, [6], true), revealSystems(EMPIRE, [6])];
    await removed;
    expect(await Promise.all(edits)).toEqual([false, false]);
    expect(mockedIpc.surveyOp).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });
});
