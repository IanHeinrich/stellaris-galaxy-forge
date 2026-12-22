import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { Issue } from "../generated/Issue";
import type { SaveReply } from "../generated/SaveReply";
import { detail } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { OPEN_RESULT, saveResult } from "./fixture";
import { useIssuesStore } from "./issuesStore";
import { answers, edit, resetSession, session, withIssues } from "./sessionFixture";

beforeEach(resetSession);

describe("links the edits broke", () => {
  const finding = (code: "reference_broken" | "reference_mismatch", text: string): Issue => ({
    severity: code === "reference_broken" ? "error" : "warning",
    code,
    message: detail(text),
    systems: [],
    note: false,
  });
  const LOST = finding("reference_broken", "fleet 362 has no ship left");
  const TWICE = finding("reference_mismatch", "starbase 35 is listed twice");
  const BROKEN: SaveReply = { outcome: "links_broken", findings: [LOST, TWICE] };
  const DISAGREE: SaveReply = { outcome: "links_disagree", findings: [TWICE] };
  const COPY = "C:/saves/copy.sav";

  const listed = () => useIssuesStore.getState().issues;

  beforeEach(async () => {
    await session().openSave(OPEN_RESULT.path);
    await edit();
    withIssues([]);
    mockedIpc.confirm.mockClear();
  });

  /** Holds the question a save asks until the test answers it. */
  function held(): (ok: boolean) => void {
    let answer!: (ok: boolean) => void;
    mockedIpc.confirm.mockReturnValueOnce(new Promise<boolean>((r) => (answer = r)));
    return (ok) => answer(ok);
  }

  it("Cancel on a link that breaks the game writes nothing, lists it and keeps the edits", async () => {
    mockedIpc.save.mockResolvedValueOnce(BROKEN);
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await session().save();

    expect(mockedIpc.confirm).toHaveBeenCalledTimes(1);
    expect(mockedIpc.confirm).toHaveBeenCalledWith(
      expect.stringContaining("fleet 362 has no ship left"),
      expect.objectContaining({
        title: "Broken link in the save",
        okLabel: "Save as a copy",
        cancelLabel: "Cancel",
      }),
    );
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
    expect(mockedIpc.saveCopy).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ dirty: true, lastSave: null, error: null, saving: false });
    expect(session().checkingSave).toBe(false);
    expect(listed()).toEqual([LOST, TWICE]);
  });

  it("Save as a copy writes where the player picks, and the session stays where it was", async () => {
    mockedIpc.save.mockResolvedValueOnce(BROKEN);
    mockedIpc.saveDialog.mockResolvedValueOnce(COPY);
    mockedIpc.saveCopy.mockResolvedValueOnce(saveResult({ path: COPY, dirty: true }));
    await session().save();

    expect(mockedIpc.saveDialog).toHaveBeenCalledWith(
      expect.objectContaining({ defaultPath: OPEN_RESULT.path!.replace(".sav", " copy.sav") }),
    );
    expect(mockedIpc.saveCopy).toHaveBeenCalledExactlyOnceWith(COPY);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session()).toMatchObject({ path: OPEN_RESULT.path, dirty: true, lastSave: null });
    expect(session().notice).toContain(COPY);
  });

  it("Cancel in the copy's picker writes nothing", async () => {
    mockedIpc.save.mockResolvedValueOnce(BROKEN);
    mockedIpc.saveDialog.mockResolvedValueOnce(null);
    await session().save();
    expect(mockedIpc.saveCopy).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().checkingSave).toBe(false);
  });

  it("Cancel on links that disagree writes nothing and lists them past the next edit", async () => {
    mockedIpc.save.mockResolvedValueOnce(DISAGREE);
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await session().save();

    expect(mockedIpc.confirm).toHaveBeenCalledWith(
      expect.stringContaining("starbase 35 is listed twice"),
      expect.objectContaining({
        title: "Links in the save disagree",
        okLabel: "Save anyway",
        cancelLabel: "Cancel",
      }),
    );
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().dirty).toBe(true);
    session().noteEdit({ issues: [], dirty: true });
    expect(listed()).toEqual([TWICE]);
  });

  it("Save anyway writes them, and the next save clears them without the issues question", async () => {
    answers.saveIssues = null;
    mockedIpc.save.mockResolvedValueOnce(DISAGREE);
    mockedIpc.save.mockResolvedValue(saveResult());
    await session().save();

    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
    expect(mockedIpc.save).toHaveBeenNthCalledWith(2, false, true);
    expect(session().dirty).toBe(false);
    expect(listed()).toEqual([TWICE]);

    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenNthCalledWith(3);
    expect(mockedIpc.confirm).toHaveBeenCalledTimes(1);
    expect(listed()).toEqual([]);
  });

  it("Overwrite and Save anyway both hold for the write that follows them", async () => {
    mockedIpc.save.mockRejectedValueOnce({ kind: "changed_on_disk", message: detail("changed") });
    mockedIpc.save.mockResolvedValueOnce(DISAGREE);
    mockedIpc.save.mockResolvedValueOnce(saveResult());
    const done = session().save();
    await until(() => expect(session().changedOnDiskPrompt).not.toBeNull());
    session().answerChangedOnDisk("overwrite");
    await done;

    expect(mockedIpc.save).toHaveBeenNthCalledWith(2, true);
    expect(mockedIpc.save).toHaveBeenNthCalledWith(3, true, true);
    expect(session().dirty).toBe(false);
  });

  it("Save as takes the same questions to the path it picked", async () => {
    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    mockedIpc.saveAs.mockResolvedValueOnce(DISAGREE);
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: "C:/saves/other.sav" }));
    await session().saveAs();

    expect(mockedIpc.saveDialog).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveAs).toHaveBeenNthCalledWith(2, "C:/saves/other.sav", false, true);
    expect(session().path).toBe("C:/saves/other.sav");
  });

  it.each([
    ["broken", BROKEN],
    ["disagreeing", DISAGREE],
  ])("Ctrl+S while the question over %s links is open does nothing", async (_, reply) => {
    mockedIpc.save.mockResolvedValueOnce(reply);
    const answer = held();
    const first = session().save();
    await until(() => expect(mockedIpc.confirm).toHaveBeenCalledTimes(1));

    await session().save();
    await session().saveAs();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.confirm).toHaveBeenCalledTimes(1);
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();

    answer(false);
    await first;
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("two quick saves of a clean document write once and ask nothing", async () => {
    mockedIpc.save.mockResolvedValue(saveResult());
    await Promise.all([session().save(), session().save()]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(mockedIpc.confirm).not.toHaveBeenCalled();
  });

  it("a prompt spells out three findings and counts the rest", async () => {
    const findings = ["a", "b", "c", "d", "e"].map((x) =>
      finding("reference_mismatch", `finding ${x}`),
    );
    mockedIpc.save.mockResolvedValueOnce({ outcome: "links_disagree", findings });
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await session().save();
    expect(mockedIpc.confirm.mock.calls[0][0]).toContain(
      "finding a\nfinding b\nfinding c\nAnd 2 more, in the Issues tab.",
    );
  });

  it("another document starts with none of them", async () => {
    mockedIpc.save.mockResolvedValueOnce(DISAGREE);
    mockedIpc.confirm.mockResolvedValueOnce(false);
    await session().save();
    await session().openSave(OPEN_RESULT.path);
    expect(listed()).toEqual(OPEN_RESULT.issues);
  });
});
