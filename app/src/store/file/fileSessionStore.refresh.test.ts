import { beforeEach, describe, expect, it, vi } from "vitest";

import type { DocumentChanged } from "../../generated/DocumentChanged";
import type { EditResult } from "../../generated/EditResult";
import type { OpenResult } from "../../generated/OpenResult";
import { applyOp } from "../editor/editorEdits";
import { useEditorStore } from "../editorStore";
import { diskChangeShown } from "./fileSessionStore.refresh";
import { editResult, OPEN_RESULT, SCENARIO_RESULT, saveResult } from "../fixture";
import { useGalaxyStore } from "../galaxyStore";
import { edit, resetSession, session } from "../sessionFixture";
import { useToolStore } from "../toolStore";
import { mockedIpc } from "../../test/ipc";
import { later, until } from "../../test/wait";
import { detail } from "../../test/builders";
import { goOn, questions } from "../../test/questions";

let heard: ((changed: DocumentChanged) => void) | null = null;

beforeEach(() => {
  resetSession();
  heard = null;
  mockedIpc.onDocumentChanged.mockImplementation(async (handler) => {
    heard = handler;
    return () => undefined;
  });
});

/** Long enough for an edit that is not held back to reach the shell. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

function changed(over: Partial<DocumentChanged> = {}): DocumentChanged {
  return { path: SCENARIO_RESULT.path, change: "changed", dirty: false, ...over };
}

/** The scenario as the file now reads: system 3 taken out. */
const REREAD: OpenResult & { path: string } = {
  ...SCENARIO_RESULT,
  galaxy: {
    ...SCENARIO_RESULT.galaxy,
    systems: SCENARIO_RESULT.galaxy.systems.filter((s) => s.id !== 3),
  },
};

async function openScenario(): Promise<void> {
  mockedIpc.openDocument.mockResolvedValueOnce(SCENARIO_RESULT);
  await session().openSave(SCENARIO_RESULT.path);
}

describe("a scenario with no unsaved changes", () => {
  beforeEach(openScenario);

  it("reads the file again by itself, keeps what is still selected and says so", async () => {
    useEditorStore.setState({ selection: [2, 3] });
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);

    heard!(changed());
    await vi.waitFor(() => expect(session().notice).not.toBeNull());

    expect(mockedIpc.reloadDocument).toHaveBeenCalledWith(false);
    expect(session().status).toBe("ready");
    expect(session().notice).toBe("Reloaded my_galaxy.txt after it changed on disk.");
    expect(useGalaxyStore.getState().systems.has(3)).toBe(false);
    expect(useEditorStore.getState().selection).toEqual([2]);
    expect(diskChangeShown(session())).toBeNull();
  });

  it("reads the one selected system again, so its page shows it", async () => {
    await useEditorStore.getState().select(2);
    await until(() => expect(useEditorStore.getState().inspected?.system.id).toBe(2));
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);

    await session().noteDiskChange(changed());

    await until(() => expect(useEditorStore.getState().inspected?.system.id).toBe(2));
    expect(useEditorStore.getState().selection).toEqual([2]);
  });

  it("keeps the view: the camera, the tilt and the empires the map hides", async () => {
    expect(useGalaxyStore.getState().framed).toBe(true);
    useToolStore.getState().setTilt(30);
    useGalaxyStore.getState().toggleCountryHidden(7);
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);

    await session().noteDiskChange(changed());

    const galaxy = useGalaxyStore.getState();
    expect(galaxy.systems.has(3)).toBe(false);
    expect(galaxy.framed).toBe(false);
    expect(galaxy.hiddenCountries).toEqual(new Set([7]));
    expect(useToolStore.getState().tilt).toBe(30);

    mockedIpc.openDocument.mockResolvedValueOnce(SCENARIO_RESULT);
    await session().reload();
    expect(useGalaxyStore.getState().framed).toBe(true);
    expect(useToolStore.getState().tilt).toBe(0);
  });

  it("says when what the file now holds can't be read through", async () => {
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);
    mockedIpc.warmDetails.mockRejectedValueOnce({ kind: "parse", message: detail("bad system") });

    await session().noteDiskChange(changed());

    await until(() => expect(session().error).toBe("bad system"));
  });

  it("asks instead when an edit made meanwhile stops the reload", async () => {
    mockedIpc.reloadDocument.mockRejectedValueOnce({
      kind: "op",
      message: detail("the document has unsaved changes"),
    });

    await session().noteDiskChange(changed());

    expect(diskChangeShown(session())).toBe("banner");
    expect(session().error).toBeNull();
  });

  it("runs an edit made while the file is being read after it, and keeps it", async () => {
    const reading = later<typeof REREAD>();
    mockedIpc.reloadDocument.mockReturnValueOnce(reading.promise);
    const noted = session().noteDiskChange(changed());
    await until(() => expect(mockedIpc.reloadDocument).toHaveBeenCalledTimes(1));

    const editing = edit();
    await settle();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    reading.land(REREAD);
    await Promise.all([noted, editing]);

    expect(useGalaxyStore.getState().systems.has(3)).toBe(false);
    expect(session()).toMatchObject({ dirty: true, rereading: false });
    expect(useEditorStore.getState().history.undo).toHaveLength(1);
  });

  it("asks instead when an edit was still being applied as the file changed", async () => {
    const applied = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(applied.promise);
    const move = { type: "MoveSystem", system: 0, x: 1, y: 1 } as const;
    const editing = applyOp(move);
    const noted = session().noteDiskChange(changed());
    applied.land(editResult());
    await Promise.all([editing, noted]);

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(diskChangeShown(session())).toBe("banner");
    expect(session()).toMatchObject({ dirty: true, rereading: false });
  });

  it("says when the file was moved or deleted, and reads nothing", async () => {
    await session().noteDiskChange(changed({ change: "gone" }));

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(session().notice).toBe("my_galaxy.txt was moved or deleted. Save writes it again.");
  });

  it("ignores a change to another file", async () => {
    await session().noteDiskChange(changed({ path: "C:/mods/elsewhere.txt" }));

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(diskChangeShown(session())).toBeNull();
  });

  it("checks the file when asked, as on window focus", async () => {
    mockedIpc.checkDocumentOnDisk.mockResolvedValueOnce(null);
    await session().checkDisk();
    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();

    mockedIpc.checkDocumentOnDisk.mockResolvedValueOnce(changed());
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);
    await session().checkDisk();
    expect(mockedIpc.reloadDocument).toHaveBeenCalledWith(false);
  });
});

describe("a scenario with unsaved changes", () => {
  beforeEach(async () => {
    await openScenario();
    await edit();
  });

  it("asks, and Keep my changes leaves the edits and their undo history", async () => {
    await session().noteDiskChange(changed({ dirty: true }));
    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(diskChangeShown(session())).toBe("banner");

    await session().answerDiskChange("keep");
    expect(diskChangeShown(session())).toBe("badge");
    expect(session().dirty).toBe(true);
    expect(useEditorStore.getState().history.undo).toHaveLength(1);

    await session().noteDiskChange(changed({ dirty: true }));
    expect(diskChangeShown(session())).toBe("badge");
  });

  it("takes down the line about an earlier reload when it asks", async () => {
    session().setNotice("Reloaded my_galaxy.txt after it changed on disk.");

    await session().noteDiskChange(changed({ dirty: true }));

    expect(diskChangeShown(session())).toBe("banner");
    expect(session().notice).toBeNull();
  });

  it("Reload drops the edits and their undo history", async () => {
    await session().noteDiskChange(changed({ dirty: true }));
    mockedIpc.reloadDocument.mockResolvedValueOnce(REREAD);

    await session().answerDiskChange("reload");

    expect(mockedIpc.reloadDocument).toHaveBeenCalledWith(true);
    expect(session().dirty).toBe(false);
    expect(useEditorStore.getState().history.undo).toHaveLength(0);
    expect(diskChangeShown(session())).toBeNull();
  });

  it("saving after Keep my changes takes the badge away, and the next change asks again", async () => {
    await session().noteDiskChange(changed({ dirty: true }));
    await session().answerDiskChange("keep");
    mockedIpc.save.mockResolvedValueOnce(saveResult({ path: SCENARIO_RESULT.path }));
    questions.mockImplementation(goOn);

    await session().save();
    expect(diskChangeShown(session())).toBeNull();

    await edit();
    vi.useFakeTimers({ toFake: ["Date"] });
    try {
      vi.setSystemTime(Date.now() + 1);
      await session().noteDiskChange(changed({ dirty: true }));
    } finally {
      vi.useRealTimers();
    }
    expect(diskChangeShown(session())).toBe("banner");
  });
});

describe("a save", () => {
  it("asks even with no unsaved changes", async () => {
    await session().openSave(OPEN_RESULT.path);

    await session().noteDiskChange(changed({ path: OPEN_RESULT.path }));

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(diskChangeShown(session())).toBe("banner");
  });

  it("Reload waits for an edit still being applied, then says what reloading drops", async () => {
    await session().openSave(OPEN_RESULT.path);
    await session().noteDiskChange(changed({ path: OPEN_RESULT.path }));
    const applied = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(applied.promise);
    const move = { type: "MoveSystem", system: 0, x: 1, y: 1 } as const;
    const editing = applyOp(move);
    const reloading = session().answerDiskChange("reload");
    applied.land(editResult());
    await Promise.all([editing, reloading]);

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ dirty: true, rereading: false });
    expect(diskChangeShown(session())).toBe("banner");

    mockedIpc.reloadDocument.mockResolvedValueOnce(OPEN_RESULT);
    await session().answerDiskChange("reload");
    expect(mockedIpc.reloadDocument).toHaveBeenCalledExactlyOnceWith(true);
    expect(session().dirty).toBe(false);
  });

  it("Reload leaves a document opened while it waited alone", async () => {
    await session().openSave(OPEN_RESULT.path);
    await session().noteDiskChange(changed({ path: OPEN_RESULT.path }));
    const reloading = session().answerDiskChange("reload");
    const opening = openScenario();
    await Promise.all([reloading, opening]);

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(session()).toMatchObject({ path: SCENARIO_RESULT.path, rereading: false });
  });

  it("Not now takes back a Reload still waiting, and saves go on", async () => {
    await session().openSave(OPEN_RESULT.path);
    await session().noteDiskChange(changed({ path: OPEN_RESULT.path }));
    const reloading = session().answerDiskChange("reload");
    await session().answerDiskChange("keep");
    await reloading;

    expect(mockedIpc.reloadDocument).not.toHaveBeenCalled();
    expect(session().rereading).toBe(false);
    expect(diskChangeShown(session())).toBe("badge");
  });
});
