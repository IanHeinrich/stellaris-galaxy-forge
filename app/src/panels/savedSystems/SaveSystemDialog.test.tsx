import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { EditResult } from "../../generated/EditResult";
import type { SavedSystemPreview } from "../../generated/SavedSystemPreview";
import { dayText } from "../../lib/text";
import { bindStores } from "../../store/bindStores";
import { runEdit } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { editResult, OPEN_RESULT, SCENARIO_RESULT } from "../../store/fixture";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { useSaveSystemStore } from "../../store/pickers/saveSystemStore";
import { armSession, resetStores } from "../../store/storeFixture";
import {
  detail,
  pickSummary,
  planetSummary,
  savedList,
  savedSystem,
  systemDetails,
} from "../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../test/drawn";
import { buttons, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { later, until } from "../../test/wait";
import { ContextMenu } from "../overlays/ContextMenu";
import { NameInput } from "./NameInput";
import { SaveSystemDialog } from "./SaveSystemDialog";

bindStores();

const PREVIEW: SavedSystemPreview = {
  name: { Fixed: "NAME_Sol" },
  summary: pickSummary({ planets: { min: 6, max: 6 } }),
  left: [],
};
const SOL = savedSystem("sol", { name: { Typed: "Sol" }, saved: "2025-12-12" });

const dialog = () => useSaveSystemStore.getState();
const render = () => drawnBy(() => renderToStaticMarkup(<SaveSystemDialog />));
const type = (name: string) => {
  render();
  drawnField(NameInput, "Name").onChange(name);
};
const submit = () => {
  render();
  const form = lastDrawn(({ type }) => type === "form", "the form") as {
    onSubmit(e: unknown): void;
  };
  form.onSubmit({ preventDefault: vi.fn() });
};

/** An edit that moved each system as `pairs` say. */
const removed = (...pairs: [number, number | null][]) =>
  editResult({ delta: { systems: [], renumbered: pairs } });

/** Opens the dialog for system 1, once its preview is in. */
async function openDialog(preview: Partial<SavedSystemPreview> = {}) {
  mockedIpc.previewSavedSystem.mockResolvedValue({ ...PREVIEW, ...preview });
  dialog().openFor(1);
  await until(() => expect(dialog().kept.kind).toBe("ready"));
}

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT);
  mockedIpc.getNames.mockResolvedValue({ NAME_Sol: "Sol" });
  mockedIpc.getSystemDetails.mockResolvedValue([
    systemDetails({
      id: 1,
      planets: [
        planetSummary({ id: 10, role: "planet" }),
        planetSummary({ id: 11, role: "moon", parent: 10, moon: true }),
      ],
    }),
  ]);
  mockedIpc.saveSystem.mockResolvedValue(SOL);
});

const menu = (id: number) => {
  useMapChromeStore.getState().openContextMenu({ target: { kind: "system", id }, x: 0, y: 0 });
  return drawnBy(() => renderToStaticMarkup(<ContextMenu />));
};

describe("the menu of a system", () => {
  it("offers to save it above Delete, and opens the dialog", () => {
    const entries = buttons(menu(1));
    expect(entries.indexOf("Save to My systems…")).toBeGreaterThan(0);
    const run = lastDrawn(
      ({ props }) => props.children === "Save to My systems…" && typeof props.run === "function",
      "the entry",
    ) as { run(): void };
    run.run();
    expect(dialog().system).toBe(1);
  });

  it("doesn't for several systems, or in a scenario", async () => {
    await useEditorStore.getState().setSelection([0, 1], "replace");
    expect(menu(1)).not.toContain("Save to My systems");

    await openWith(SCENARIO_RESULT);
    expect(menu(1)).not.toContain("Save to My systems");
  });
});

describe("the Save to My systems dialog", () => {
  it("says what is saved, and what stays behind only when something does", async () => {
    await openDialog();
    expect(shown(render())).toContain("Star Class M Star Planets 6, and 1 moon");
    expect(render()).not.toContain("Stays behind");

    await openDialog({ left: [{ kind: "colony", count: 1 }] });
    expect(shown(render())).toContain("Stays behind 1 colony");
  });

  it("sends an unchanged name as null, and says it was saved", async () => {
    await openDialog();
    expect(drawnFieldValue()).toBe(dialog().name ?? "Sol");
    type(" Sol ");
    submit();
    await until(() => expect(dialog().system).toBeNull());
    expect(mockedIpc.saveSystem).toHaveBeenCalledExactlyOnceWith(1, null, null);
    expect(useFileSessionStore.getState().notice).toBe("Saved Sol to My systems.");
  });

  it("sends a new name trimmed", async () => {
    await openDialog();
    type(" Emberfall ");
    submit();
    await until(() => expect(mockedIpc.saveSystem).toHaveBeenCalled());
    expect(mockedIpc.saveSystem).toHaveBeenCalledWith(1, "Emberfall", null);
  });

  it("offers Keep both and Replace for a taken name, and Enter takes Keep both", async () => {
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([SOL]));
    await openDialog();
    type(" sOL");
    const html = render();
    expect(shown(html)).toContain(
      `You already have a system called Sol, saved ${dayText("2025-12-12", "past")}.`,
    );
    expect(buttons(html)).toEqual(["Cancel", "Replace", "Keep both"]);
    expect(html.match(/type="submit"[^>]*>([^<]+)/)?.[1]).toBe("Keep both");
    submit();
    await until(() => expect(mockedIpc.saveSystem).toHaveBeenCalledWith(1, "sOL", null));

    await openDialog();
    render();
    drawnButton("Replace").onClick();
    await until(() => expect(mockedIpc.saveSystem).toHaveBeenLastCalledWith(1, null, "sol"));

    await openDialog();
    type("Emberfall");
    expect(buttons(render())).toEqual(["Cancel", "Save"]);
  });

  it("stays open with why the system wasn't saved, or can't be", async () => {
    await openDialog();
    mockedIpc.saveSystem.mockRejectedValue({ kind: "io", message: detail("The disk is full") });
    submit();
    await until(() => expect(render()).toContain("The disk is full"));
    expect(dialog().system).toBe(1);
    expect(drawnButton("Save").disabled).toBe(false);

    mockedIpc.previewSavedSystem.mockRejectedValue({ kind: "op", message: detail("Too much") });
    dialog().openFor(1);
    await until(() => expect(render()).toContain("Too much"));
    expect(drawnButton("Save").disabled).toBe(true);
  });

  it("saves the system it was opened for, whatever number the edits on their way give it", async () => {
    const [removal, undo] = [later<EditResult>(), later<EditResult>()];
    void runEdit(() => removal.promise);
    mockedIpc.previewSavedSystem.mockResolvedValue(PREVIEW);
    dialog().openFor(1);
    removal.land(removed([0, null], [1, 0]));
    await until(() => expect(dialog().kept.kind).toBe("ready"));
    expect(mockedIpc.previewSavedSystem).toHaveBeenCalledExactlyOnceWith(0);
    expect(mockedIpc.getSystemDetails).toHaveBeenLastCalledWith([0]);

    await runEdit(() => Promise.resolve(removed([0, 7])));
    void runEdit(() => undo.promise);
    submit();
    undo.land(removed([7, 1]));
    await until(() => expect(dialog().system).toBeNull());
    expect(mockedIpc.saveSystem).toHaveBeenCalledExactlyOnceWith(1, null, null);
  });

  it("closes when its system is deleted, or the document replaced, before it is read or saved", async () => {
    const removal = later<EditResult>();
    void runEdit(() => removal.promise);
    dialog().openFor(1);
    removal.land(removed([1, null]));
    await until(() => expect(dialog().system).toBeNull());
    expect(mockedIpc.previewSavedSystem).not.toHaveBeenCalled();

    await openDialog();
    await runEdit(() => Promise.resolve(removed([1, null])));
    submit();
    await until(() => expect(dialog().system).toBeNull());

    await openDialog();
    const edit = later<EditResult>();
    void runEdit(() => edit.promise);
    submit();
    await openWith(OPEN_RESULT);
    edit.land(editResult({}));
    await until(() => expect(dialog().system).toBeNull());
    expect(mockedIpc.saveSystem).not.toHaveBeenCalled();
  });

  it("offers Save again once the system it was to replace is gone", async () => {
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([SOL]));
    await openDialog();
    render();
    mockedIpc.saveSystem.mockRejectedValue({ kind: "op", message: detail("It is gone") });
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([]));
    drawnButton("Replace").onClick();
    await until(() => expect(buttons(render())).toEqual(["Cancel", "Save"]));
    expect(render()).toContain("It is gone");
  });

  it("has My systems list what it saved", async () => {
    await openDialog();
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([SOL]));
    submit();
    await until(() =>
      expect(useSavedSystemsStore.getState().list).toEqual({
        kind: "ready",
        value: savedList([SOL]),
      }),
    );
  });

  it("goes with the file it is about", async () => {
    await openDialog();
    await openWith(OPEN_RESULT);
    expect(render()).toBe("");
  });
});

/** The name the dialog shows. */
function drawnFieldValue(): string {
  render();
  return drawnField(NameInput, "Name").value;
}
