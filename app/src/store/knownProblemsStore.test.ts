import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { KnownProblem } from "../generated/KnownProblem";
import type { TurnedOffEdit } from "../generated/TurnedOffEdit";
import { detail, knownProblem } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { useEditorStore } from "./editorStore";
import { editResult, OPEN_RESULT, saveResult } from "./fixture";
import { listShown, uncheckedShown, useKnownProblemsStore } from "./knownProblemsStore";
import { PREF_KEYS } from "./prefKeys";
import { answers, asked, edit, resetSession, session, stored, wording } from "./sessionFixture";

const known = () => useKnownProblemsStore.getState();
const shows = () => ({ listed: listShown(known()), unchecked: uncheckedShown(known()) });

const CRASH = knownProblem();
const WARNED = knownProblem({ level: "warn", ops: ["RenameEmpire"], title: "Renaming an empire" });
const LEVEL = knownProblem({ ops: ["SetLeaderLevel"], harm: "unchecked", issue: null });

/** What the core says is in force from here on. */
function inForce(problems: KnownProblem[], unchecked_game: string | null = null): void {
  mockedIpc.knownProblems.mockResolvedValue({ problems, unchecked_game });
}

async function open(): Promise<void> {
  await session().openSave(OPEN_RESULT.path);
  await until(() => expect(mockedIpc.knownProblems).toHaveBeenCalled());
}

beforeEach(resetSession);

describe("the notice of what is known to be broken", () => {
  it("shows when an edit is turned off or doubtful", async () => {
    await open();
    await known().read();
    expect(shows()).toEqual({ listed: false, unchecked: null });

    inForce([WARNED]);
    await known().read();
    expect(shows()).toEqual({ listed: true, unchecked: null });
  });

  it("stays away once dismissed until the edits turned off change", async () => {
    inForce([CRASH]);
    await open();
    await known().read();
    known().dismiss();
    expect(shows().listed).toBe(false);

    await known().read();
    await session().openSave(OPEN_RESULT.path);
    await until(() => expect(known().problems).toHaveLength(1));
    expect(shows().listed).toBe(false);

    inForce([CRASH, LEVEL]);
    await known().read();
    expect(shows().listed).toBe(true);
  });

  it("names a newer game until dismissed for that version, across restarts", async () => {
    inForce([], "4.7");
    await open();
    await known().read();
    expect(shows()).toEqual({ listed: false, unchecked: "4.7" });

    known().dismiss();
    expect(shows().unchecked).toBeNull();
    expect(stored.get(PREF_KEYS.uncheckedGame)).toBe(JSON.stringify("4.7"));

    inForce([], "4.8");
    await known().read();
    expect(shows().unchecked).toBe("4.8");
  });

  it("forgets a closed document's problems", async () => {
    inForce([CRASH]);
    await open();
    await known().read();
    await session().close();
    expect(known().problems).toEqual([]);
  });

  it("keeps the last answer when two reads cross", async () => {
    let first!: (value: { problems: KnownProblem[]; unchecked_game: null }) => void;
    mockedIpc.knownProblems.mockReturnValueOnce(new Promise((resolve) => (first = resolve)));
    const old = known().read();
    inForce([LEVEL]);
    await known().read();
    first({ problems: [CRASH], unchecked_game: null });
    await old;
    expect(known().problems).toEqual([LEVEL]);
  });
});

describe("making an edit with a known problem", () => {
  beforeEach(open);

  const move = () => useEditorStore.getState().moveNebula(0, 5, 5);

  it("tells why one turned off is refused, each time, and changes nothing", async () => {
    const refusal = { kind: "op", message: CRASH.message, problem: CRASH };
    mockedIpc.applyOp.mockRejectedValueOnce(refusal).mockRejectedValueOnce(refusal);
    await move();
    expect(known().told).toEqual(CRASH);
    known().closeTold();
    await move();
    expect(known().told).toEqual(CRASH);
    expect(session().error).toBeNull();
    expect(session().dirty).toBe(false);
  });

  it("makes one only warned of, and tells the warning the first time", async () => {
    const made = { ...editResult(), warning: WARNED };
    mockedIpc.applyOp.mockResolvedValueOnce(made).mockResolvedValueOnce(made);
    await move();
    expect(session().dirty).toBe(true);
    expect(known().told).toEqual(WARNED);
    known().closeTold();
    await move();
    expect(known().told).toBeNull();
  });

  it("leaves any other refusal to the status bar", async () => {
    mockedIpc.applyOp.mockRejectedValueOnce({ kind: "op", message: detail("no such system") });
    await move();
    expect(known().told).toBeNull();
    expect(session().error).toBe("no such system");
  });
});

describe("saving with an edit that has been turned off since", () => {
  const made = (seq: number, problem: KnownProblem): TurnedOffEdit => ({
    entry: { seq, description: detail(problem.title) },
    problem,
  });

  beforeEach(async () => {
    inForce([CRASH]);
    await open();
    await known().read();
    await edit();
    mockedIpc.getIssues.mockResolvedValue([]);
    mockedIpc.save.mockResolvedValue(saveResult());
  });

  it("asks with Cancel in focus, naming the edit, and writes nothing on Cancel", async () => {
    mockedIpc.turnedOffEdits.mockResolvedValue([made(1, CRASH)]);
    answers.saveAnyway = false;
    await session().save();

    expect(asked).toHaveLength(1);
    expect(asked[0].focus).toBe("cancel");
    expect(wording(asked[0])).toEqual({
      title: "One of your edits is turned off",
      question:
        "One of your edits can make the save crash in Stellaris 4.7: Deleting a megastructure.\n\nSave anyway?",
      ok: "Save anyway",
    });
    expect(mockedIpc.save).not.toHaveBeenCalled();
  });

  it("asks once while the edits and the list stand, and again when either changes", async () => {
    mockedIpc.turnedOffEdits.mockResolvedValue([made(1, CRASH)]);
    await session().save();
    await edit();
    await session().save();
    expect(asked).toHaveLength(1);
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);

    mockedIpc.turnedOffEdits.mockResolvedValue([made(1, CRASH), made(2, CRASH)]);
    await edit();
    await session().save();
    expect(asked).toHaveLength(2);
    expect(wording(asked[1]).question).toContain(
      "2 of your edits can make the save crash in Stellaris 4.7: Deleting a megastructure.",
    );
    expect(wording(asked[1]).title).toBe("Some of your edits are turned off");

    inForce([CRASH, LEVEL]);
    await known().read();
    await edit();
    await session().save();
    expect(asked).toHaveLength(3);
  });

  it("asks before Save as picks a file, a sentence for each harm", async () => {
    mockedIpc.turnedOffEdits.mockResolvedValue([made(1, CRASH), made(2, LEVEL)]);
    answers.saveAnyway = false;
    await session().saveAs();
    expect(wording(asked[0]).question).toBe(
      "One of your edits can make the save crash in Stellaris 4.7: Deleting a megastructure.\n\n" +
        "One of your edits hasn't been checked with Stellaris 4.7 yet: Deleting a megastructure.\n\n" +
        "Save anyway?",
    );
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();
  });

  it("does not ask when none is off", async () => {
    await session().save();
    expect(asked).toEqual([]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });
});
