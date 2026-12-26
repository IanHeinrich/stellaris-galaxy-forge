import { beforeEach, describe, expect, it } from "vitest";

import type { EditResult } from "../../generated/EditResult";
import { paintStroke } from "./brushEdits";
import { openFixtureSave, sessionError } from "../editorFixture";
import { updateEmpireCounts } from "./headerEdits";
import { editResult } from "../fixture";
import { mockedIpc } from "../../test/ipc";
import { flush } from "../../test/flush";
import { detail } from "../../test/builders";

const headerEmpireCounts = mockedIpc.headerEmpireCounts;

beforeEach(async () => {
  await openFixtureSave();
});

describe("header empire counts", () => {
  it("updateEmpireCounts writes what the shell computes as one SetHeaderKeys", async () => {
    const entries: Array<[string, string]> = [
      ["num_empires", "{ min = 0 max = 4 }"],
      ["num_empire_default", "3"],
    ];
    headerEmpireCounts.mockResolvedValueOnce(entries);
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    await updateEmpireCounts();
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({ type: "SetHeaderKeys", entries });
  });

  it("updateEmpireCounts counts only once the edits queued before it have landed", async () => {
    let land: (result: EditResult) => void = () => undefined;
    mockedIpc.applyOp.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const painting = paintStroke([{ x: 100, y: 100 }], []);
    headerEmpireCounts.mockResolvedValueOnce([["num_empire_default", "3"]]);
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());

    const counting = updateEmpireCounts();
    await flush();
    expect(headerEmpireCounts).not.toHaveBeenCalled();

    land(editResult());
    await Promise.all([painting, counting]);
    expect(headerEmpireCounts).toHaveBeenCalledTimes(1);
    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op.type)).toEqual(["Batch", "SetHeaderKeys"]);
  });

  it("updateEmpireCounts reports a shell that refuses and sends nothing", async () => {
    headerEmpireCounts.mockRejectedValueOnce({ kind: "op", message: detail("only a scenario") });
    await updateEmpireCounts();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(sessionError()).toBe("only a scenario");
  });
});
