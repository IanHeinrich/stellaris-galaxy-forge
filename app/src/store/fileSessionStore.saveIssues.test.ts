import { beforeEach, describe, expect, it } from "vitest";
import type { SystemNode } from "../generated/SystemNode";
import { duplicateNameNote, reservedSpawnsNote } from "../lib/issues";
import { paintModView } from "../test/builders";
import { applyOp } from "./editor/editorEdits";
import { type SaveIssuesAnswer } from "./fileSessionStore";
import { OPEN_RESULT, SCENARIO_RESULT, SYSTEMS, editResult, saveResult } from "./fixture";
import { filteredIssues, useIssuesStore } from "./issuesStore";
import { useLayoutStore } from "./app/layoutStore";
import { PREF_KEYS } from "./app/prefKeys";
import { answers, resetSession, session, stored, withIssues, withPaintMod } from "./sessionFixture";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";

beforeEach(resetSession);

/** An issue the save opens with, and the same one of a system an edit left without lanes. */
const ISOLATED = OPEN_RESULT.issues[0];
const CAUSED = { ...ISOLATED, systems: [3] };

/** The findings after an edit that caused `CAUSED`. */
function causeAnIssue(): void {
  session().noteEdit({ issues: [ISOLATED, CAUSED], dirty: true });
}

describe("issues a save stops on", () => {
  beforeEach(async () => {
    answers.saveIssues = null;
    await session().openSave(OPEN_RESULT.path);
    causeAnIssue();
  });

  /** Runs `start`, answers the dialog it raises, and waits for the save to settle. */
  async function answering(answer: SaveIssuesAnswer, start: () => Promise<void>): Promise<number> {
    const done = start();
    await until(() => expect(session().saveIssuesPrompt).not.toBeNull());
    const { count } = session().saveIssuesPrompt!;
    session().answerSaveIssues(answer);
    await done;
    return count;
  }

  it("the problems the save already had never ask", async () => {
    session().noteEdit({ issues: [ISOLATED], dirty: true });
    mockedIpc.save.mockResolvedValueOnce(saveResult({ dirty: false }));
    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("View issues lists what the save asked about, whatever the tab listed before", async () => {
    useIssuesStore.setState({ filter: "baseline", code: "entry_skipped" });
    await answering("review", () => session().save());
    const { issues, baseline, filter, code } = useIssuesStore.getState();
    expect(filteredIssues(issues, baseline, filter, code)).toEqual([CAUSED]);
  });

  it("View issues closes the window the player was leaving the file from, which covers the tab", async () => {
    useLayoutStore.setState({ openDialog: true, scenarioDialog: true });
    await answering("review", () => session().save());
    expect(useLayoutStore.getState()).toMatchObject({ openDialog: false, scenarioDialog: false });
  });

  it("View issues shows the tab, flashes the list and pauses the save, leaving the dock preference", async () => {
    useLayoutStore.getState().toggleDock();
    expect(await answering("review", () => session().save())).toBe(1);

    expect(useLayoutStore.getState().tab).toBe("issues");
    expect(useLayoutStore.getState().collapsed).toBe(false);
    expect(stored.get(PREF_KEYS.dockCollapsed)).toBe("true");
    expect(useIssuesStore.getState().attention).toBe(true);
    expect(session().pausedSave).toMatchObject({ count: 1, keys: ["system_isolated:3"] });
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().dismissedIssues).toEqual([]);
  });

  it("Cancel writes nothing, pauses nothing and agrees to nothing", async () => {
    await answering("cancel", () => session().save());

    expect(session().saveIssuesPrompt).toBeNull();
    expect(session().pausedSave).toBeNull();
    expect(useIssuesStore.getState().attention).toBe(false);
    expect(useLayoutStore.getState().tab).toBe("inspector");
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
    expect(session().dismissedIssues).toEqual([]);
  });

  it("Save anyway writes, and the same issues do not ask again", async () => {
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await answering("save", () => session().save());

    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().dismissedIssues).toEqual(["system_isolated:3"]);
    expect(useLayoutStore.getState().tab).toBe("inspector");

    causeAnIssue();
    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenCalledTimes(2);
  });

  it("an issue with another code or other systems asks again", async () => {
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await answering("save", () => session().save());

    session().noteEdit({ issues: [CAUSED, { ...ISOLATED, systems: [4] }], dirty: true });
    expect(await answering("save", () => session().save())).toBe(2);

    session().noteEdit({
      issues: [CAUSED, { ...ISOLATED, severity: "error", code: "disconnected" }],
      dirty: true,
    });
    await answering("save", () => session().save());
    expect(mockedIpc.save).toHaveBeenCalledTimes(3);
  });

  it("info issues and notes never ask", async () => {
    withIssues([{ ...ISOLATED, severity: "info" }, duplicateNameNote("Elysium", "other.txt")]);
    mockedIpc.save.mockResolvedValueOnce(saveResult({ dirty: false }));
    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(useLayoutStore.getState().tab).toBe("inspector");
  });

  it("the reserved seats note asks, since the map would not play as designed", async () => {
    withIssues([reservedSpawnsNote([2])]);
    await answering("review", () => session().save());
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(useLayoutStore.getState().tab).toBe("issues");
  });

  it("the reserved seats a file opened with never ask, and one an edit reserves does", async () => {
    const reserved = (id: number): SystemNode => ({
      ...SYSTEMS[id],
      spawn_script: {
        paint_a_galaxy: { kind: { reserved: "a" }, random_value: 2, player: false },
      },
    });
    mockedIpc.openDocument.mockResolvedValueOnce({
      ...SCENARIO_RESULT,
      painted: true,
      galaxy: {
        ...SCENARIO_RESULT.galaxy,
        systems: SYSTEMS.map((s) => (s.id === 2 ? reserved(2) : s)),
      },
    });
    await session().requestOpen(SCENARIO_RESULT.path, { listings: null });
    await withPaintMod(paintModView({ reserved_spawns: false }));
    const { issues, baseline } = useIssuesStore.getState();
    expect(issues.map((issue) => issue.code)).toEqual([
      "system_isolated",
      "reserved_spawns_missing",
    ]);
    expect(filteredIssues(issues, baseline, "new", null)).toEqual([]);
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);

    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({ delta: { systems: [reserved(1)] }, issues: SCENARIO_RESULT.issues }),
    );
    await applyOp({ type: "SetSpawnScript", system: 1, script: null });
    expect(await answering("save", () => session().save())).toBe(1);
  });

  it("the first save of a scenario taken from a save asks about its issues, and the next doesn't", async () => {
    mockedIpc.openAsScenario.mockResolvedValueOnce({ ...SCENARIO_RESULT, path: null });
    await session().openScenarioFrom(OPEN_RESULT.path!);
    const path = "C:/scenarios/mine.txt";
    mockedIpc.saveDialog.mockResolvedValue(path);
    mockedIpc.saveAs.mockResolvedValue(saveResult({ path, dirty: false }));
    mockedIpc.save.mockResolvedValue(saveResult({ path, dirty: false }));
    expect(await answering("review", () => session().save())).toBe(1);
    const { issues, baseline, filter, code } = useIssuesStore.getState();
    expect(filteredIssues(issues, baseline, filter, code)).toEqual(SCENARIO_RESULT.issues);

    expect(await answering("save", () => session().save())).toBe(1);
    expect(mockedIpc.saveAs).toHaveBeenCalledTimes(1);
    await session().save();
    expect(session().saveIssuesPrompt).toBeNull();
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
  });

  it("saveAs and saving into the mod ask once, before the picker", async () => {
    await answering("cancel", () => session().saveAs());
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();

    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: "C:/saves/other.sav" }));
    await answering("save", () => session().saveAs());
    expect(mockedIpc.saveAs).toHaveBeenCalledTimes(1);

    mockedIpc.openDocument.mockResolvedValueOnce(SCENARIO_RESULT);
    await session().requestOpen(SCENARIO_RESULT.path, { listings: null });
    await withPaintMod(paintModView());
    causeAnIssue();
    await answering("cancel", () => session().saveIntoPaintMod());
    expect(mockedIpc.saveDialog).toHaveBeenCalledTimes(1);
  });

  it("opening or closing a document forgets what was dismissed", async () => {
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await answering("save", () => session().save());
    expect(session().dismissedIssues).toEqual(["system_isolated:3"]);

    await session().openSave(OPEN_RESULT.path);
    expect(session().dismissedIssues).toEqual([]);
    causeAnIssue();
    await answering("save", () => session().save());

    await session().close();
    expect(session().dismissedIssues).toEqual([]);
  });
});

describe("the paused save bar", () => {
  beforeEach(async () => {
    answers.saveIssues = null;
    await session().openSave(OPEN_RESULT.path);
    causeAnIssue();
  });

  /** Leaves `start` paused on the one issue its edit caused. */
  async function pause(start: () => Promise<void> = () => session().save()): Promise<void> {
    const done = start();
    await until(() => expect(session().saveIssuesPrompt).not.toBeNull());
    session().answerSaveIssues("review");
    await done;
    expect(session().pausedSave).not.toBeNull();
  }

  it("Save anyway writes with those issues agreed to, without asking again", async () => {
    await pause();
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await session().resumePausedSave();

    expect(session().saveIssuesPrompt).toBeNull();
    expect(session().pausedSave).toBeNull();
    expect(session().dismissedIssues).toEqual(["system_isolated:3"]);
    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().dirty).toBe(false);
  });

  it("Save anyway on a paused Save as picks the picker up again", async () => {
    await pause(() => session().saveAs());
    expect(mockedIpc.saveDialog).not.toHaveBeenCalled();

    mockedIpc.saveDialog.mockResolvedValueOnce("C:/saves/other.sav");
    mockedIpc.saveAs.mockResolvedValueOnce(saveResult({ path: "C:/saves/other.sav" }));
    await session().resumePausedSave();
    expect(mockedIpc.saveAs).toHaveBeenCalledWith("C:/saves/other.sav");
    expect(session().pausedSave).toBeNull();
  });

  it("Dismiss clears the bar, writing nothing and agreeing to nothing", async () => {
    await pause();
    session().dismissPausedSave();

    expect(session().pausedSave).toBeNull();
    expect(session().dismissedIssues).toEqual([]);
    expect(mockedIpc.save).not.toHaveBeenCalled();
    expect(session().dirty).toBe(true);
  });

  it("a save that lands clears the bar", async () => {
    await pause();
    withIssues([]);
    mockedIpc.save.mockResolvedValue(saveResult({ dirty: false }));
    await session().save();

    expect(mockedIpc.save).toHaveBeenCalledTimes(1);
    expect(session().pausedSave).toBeNull();
  });

  it("closing the document clears the bar", async () => {
    await pause();
    await session().close();
    expect(session().pausedSave).toBeNull();
  });
});
