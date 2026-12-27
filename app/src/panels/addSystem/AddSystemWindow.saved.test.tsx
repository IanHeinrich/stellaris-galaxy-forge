import { beforeEach, describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { SavedSystemList } from "../../generated/SavedSystemList";
import { SAVED_GROUP, STARS_GROUP } from "../../lib/addSystemRows";
import { dayText } from "../../lib/text";
import { bindStores } from "../../store/bindStores";
import { editResult, SCENARIO_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { renameSystem } from "../../store/pickers/savedSystemActions";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { shownNow } from "../../store/pickers/addSystemStore";
import { useSaveSystemStore } from "../../store/pickers/saveSystemStore";
import { useToolStore } from "../../store/toolStore";
import {
  detail,
  placedNode,
  planetClassView,
  planetSummary,
  savedList,
  savedSystem,
  systemDetails,
} from "../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../test/drawn";
import { buttons, shown } from "../../test/elements";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { askedTexts, goOn, questions } from "../../test/questions";
import { openWith } from "../../test/session";
import { later, until } from "../../test/wait";
import { NameInput } from "../savedSystems/NameInput";
import { RenameSystemDialog } from "../savedSystems/RenameSystemDialog";
import {
  groupLabels,
  linksAt,
  openPicker,
  openSave,
  picker,
  render,
  rowKeys,
} from "./windowFixture";

bindStores();

const AT = { x: -50, y: -20 };
const EMBERFALL = savedSystem("Emberfall", {
  missing: [{ kind: "planet_class", key: "pc_a", source: "Giga" }],
});
const PARVUS = savedSystem(
  "Parvus",
  {},
  { named_bodies: [{ key: "Cinder", name: "Cinder", every: true }] },
);
const TWIN = savedSystem("Twin Lanterns");
const saved = () => useSavedSystemsStore.getState();

const press = (label: string) => {
  render();
  drawnButton(label).onClick();
};

async function openSaved(group = SAVED_GROUP) {
  await openPicker(AT, group);
  await until(() => expect(saved().list.kind).not.toBe("waiting"));
}

beforeEach(async () => {
  await openSave();
  mockedIpc.getSavedSystems.mockResolvedValue(savedList([TWIN, EMBERFALL, PARVUS]));
  mockedIpc.showSavedSystem.mockResolvedValue([]);
  mockedIpc.addSavedSystem.mockResolvedValue(editResult({ delta: { systems: [] } }));
  mockedIpc.deleteSavedSystem.mockResolvedValue();
});

describe("My systems in the Add a system window", () => {
  it("lists them by name in a group above the others, and first in All", async () => {
    await openSaved();
    const html = render();
    expect(groupLabels(html).slice(0, 2)).toEqual(["All", "My systems"]);
    expect(rowKeys(html)).toEqual(["saved:Emberfall", "saved:Parvus", "saved:Twin Lanterns"]);
    expect(shown(html)).toContain("Class M Star · 4 planets");
    expect(html.match(/>Missing mod</g)).toHaveLength(1);

    picker().setGroup(null);
    expect(rowKeys(render()).slice(0, 3)).toEqual(rowKeys(html));
  });

  it("finds one by its name or a planet's from any group that lists every row", async () => {
    await openSaved("");
    picker().setQuery("ember");
    expect(rowKeys(render())).toEqual(["saved:Emberfall"]);
    picker().setQuery("cinder");
    expect(rowKeys(render())).toEqual(["saved:Parvus"]);
  });

  it("stands with nothing saved, says how to save one, and offers Import", async () => {
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([]));
    await openSaved();
    const html = render();
    expect(groupLabels(html)).toContain("My systems");
    expect(shown(html)).toContain("No saved systems yet. Right-click a system on the map");
    expect(buttons(html)).toContain("Import…");

    picker().setGroup(STARS_GROUP);
    expect(buttons(render())).not.toContain("Import…");
  });

  it("says in their group why a file there can't be read, below the rows or with none", async () => {
    const unread = [detail('"broken.json" isn\'t a Galaxy Forge system.')];
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([PARVUS], unread));
    await openSaved();
    const html = render();
    expect(html.indexOf("broken.json")).toBeGreaterThan(html.indexOf("as-row-saved:Parvus"));
    expect(buttons(html)).not.toContain("Dismiss");
    picker().setGroup(null);
    expect(render()).not.toContain("broken.json");

    mockedIpc.getSavedSystems.mockResolvedValue(savedList([], unread));
    await saved().read();
    picker().setGroup(SAVED_GROUP);
    expect(shown(render())).toContain("No saved systems yet.");
    expect(render()).toContain("broken.json");
  });

  it("counts a planet of an asteroid class the install lacks as the row does", async () => {
    const body = (id: number, planetClass: string) =>
      planetSummary({ id, class: planetClass, role: "planet", name_key: `Body ${id}` });
    useGameDataStore.setState({
      planetClasses: new Map([["pc_barren", planetClassView("pc_barren", false)]]),
    });
    const planets = [body(1, "pc_barren"), body(2, "pc_asteroid_of_a_mod")];
    mockedIpc.showSavedSystem.mockResolvedValue([
      { node: placedNode(9, -50, -20), details: systemDetails({ id: 9, planets }), roll: null },
    ]);
    await openSaved();
    picker().highlight("saved:Parvus");
    await until(() => expect(shown(render())).toContain("Planets Body 1 "));
    expect(render()).not.toContain("Body 2");
  });

  it("says that symmetry doesn't copy a saved system", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 4 } });
    await openSaved();
    picker().highlight("saved:Parvus");
    expect(shown(render())).toContain("Symmetry doesn't copy saved systems.");
    expect(shown(render())).not.toContain("Symmetry places");
  });

  it("waits for them in their group alone", async () => {
    const read = later<SavedSystemList>();
    mockedIpc.getSavedSystems.mockReturnValueOnce(read.promise);
    await openPicker(AT, "special");
    expect(rowKeys(render()).length).toBeGreaterThan(0);
    picker().setGroup(null);
    expect(rowKeys(render()).length).toBeGreaterThan(0);

    picker().setGroup(SAVED_GROUP);
    const html = render();
    expect(html).toContain("Reading the systems…");
    expect(html).not.toContain("No saved systems yet");
    read.land(savedList([PARVUS]));
    await until(() => expect(rowKeys(render())).toEqual(["saved:Parvus"]));
  });

  it("says why they couldn't be read in their group alone, and reads them again", async () => {
    mockedIpc.getSavedSystems.mockRejectedValueOnce(new Error("no folder"));
    await openSaved();
    expect(render()).toContain("no folder");
    picker().setGroup("special");
    expect(render()).not.toContain("no folder");
    expect(rowKeys(render()).length).toBeGreaterThan(0);

    picker().setGroup(SAVED_GROUP);
    press("Try again");
    await until(() => expect(rowKeys(render())).toHaveLength(3));
  });

  it("reads them again when the game data changes", async () => {
    await openSaved();
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([PARVUS]));
    useGameDataStore.setState({ version: 1 });
    await until(() => expect(rowKeys(render())).toEqual(["saved:Parvus"]));
  });

  it("shows when one was saved, what it needs and what can be done with it", async () => {
    await openSaved();
    picker().highlight("saved:Emberfall");
    const html = render();
    expect(shown(html)).toContain(`Saved ${dayText("2025-11-28", "always")}`);
    expect(shown(html)).toContain(
      "Needs Giga, which isn't loaded. Some of its planets or stars won't be visible in the game.",
    );
    expect(buttons(html)).toEqual(expect.arrayContaining(["Rename", "Export…", "Delete"]));
    expect(buttons(html)).not.toContain("Shuffle");
    expect(html).not.toContain("Add its anomalies");
    expect(drawnButton("Place").disabled).toBe(false);

    picker().highlight("saved:Parvus");
    expect(shown(render())).not.toContain("Needs");
  });

  it("places one once with its lanes, whatever the symmetry", async () => {
    useToolStore.setState({ symmetry: { kind: "rotate", n: 4 } });
    await openSaved();
    picker().setJoin(true);
    picker().highlight("saved:Emberfall");
    await until(() => expect(picker().shown?.key).toBe("saved:Emberfall"));
    expect(mockedIpc.showSavedSystem).toHaveBeenLastCalledWith("Emberfall", -50, -20);

    press("Place");
    await until(() => expect(picker().point).toBeNull());
    const links = linksAt(-50, -20);
    expect(links.length).toBeGreaterThan(0);
    expect(mockedIpc.addSavedSystem).toHaveBeenCalledExactlyOnceWith("Emberfall", -50, -20, links);
    expect(picker().recent).toEqual(["saved:Emberfall"]);
  });

  it("offers none of it in a scenario", async () => {
    await openWith(SCENARIO_RESULT);
    mockedIpc.getSavedSystems.mockClear();
    saved().setProblems([detail("refused")]);
    await openPicker(AT, SAVED_GROUP);
    const html = render();
    expect(groupLabels(html)).not.toContain("My systems");
    expect(rowKeys(html).filter((key) => key.startsWith("saved:"))).toEqual([]);
    expect(buttons(html)).not.toContain("Import…");
    expect(html).not.toContain("refused");
    expect(mockedIpc.getSavedSystems).not.toHaveBeenCalled();
  });
});

describe("importing systems", () => {
  it("highlights the first one added, and says why a file was refused until that is dismissed", async () => {
    await openSaved();
    picker().setQuery("nothing like it");
    mockedIpc.open.mockResolvedValue(["C:/old-home.json", "C:/Ash.json"]);
    mockedIpc.importSavedSystems.mockResolvedValue([
      {
        kind: "refused",
        file: "old-home.json",
        reason: detail('"old-home.json" isn\'t a Galaxy Forge system.'),
      },
      { kind: "added", file: "Ash.json", id: "Ash" },
    ]);
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([TWIN, savedSystem("Ash")]));
    press("Import…");
    await until(() => expect(picker().highlighted).toBe("saved:Ash"));
    expect(mockedIpc.importSavedSystems).toHaveBeenCalledWith(["C:/old-home.json", "C:/Ash.json"]);
    expect(picker()).toMatchObject({ group: SAVED_GROUP, query: "" });
    expect(rowKeys(render())).toEqual(["saved:Ash", "saved:Twin Lanterns"]);
    expect(render()).toContain("old-home.json&quot; isn&#x27;t a Galaxy Forge system.");

    press("Dismiss");
    expect(render()).not.toContain("old-home.json");
  });

  it("changes nothing when no file is picked", async () => {
    await openSaved();
    saved().setProblems([detail("refused before")]);
    mockedIpc.open.mockResolvedValue(null);
    press("Import…");
    await flush();
    expect(mockedIpc.importSavedSystems).not.toHaveBeenCalled();
    expect(render()).toContain("refused before");
  });
});

describe("one of My systems", () => {
  it("is deleted once agreed to, its pin with it, and the row beside it is highlighted", async () => {
    await openSaved();
    picker().togglePin("saved:Parvus");
    picker().noteRecent("saved:Parvus");
    picker().highlight("saved:Parvus");

    questions.mockImplementation(() => null);
    press("Delete");
    await flush();
    expect(askedTexts()).toEqual([
      "Delete Parvus from My systems? This can't be undone. Systems you already added from it stay in their saves.",
    ]);
    expect(mockedIpc.deleteSavedSystem).not.toHaveBeenCalled();

    questions.mockImplementation(goOn);
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([TWIN, EMBERFALL]));
    press("Delete");
    await until(() =>
      expect(rowKeys(render())).toEqual(["saved:Emberfall", "saved:Twin Lanterns"]),
    );
    expect(mockedIpc.deleteSavedSystem).toHaveBeenCalledExactlyOnceWith("Parvus");
    expect(picker()).toMatchObject({
      pinned: [],
      recent: [],
      highlighted: "saved:Twin Lanterns",
    });
    expect(groupLabels(render())).not.toContain("Recent");
  });

  it("stays when it can't be deleted, which is said", async () => {
    await openSaved();
    picker().highlight("saved:Parvus");
    questions.mockImplementation(goOn);
    mockedIpc.deleteSavedSystem.mockRejectedValue({ kind: "io", message: detail("In use") });
    press("Delete");
    await until(() => expect(render()).toContain("In use"));
    expect(picker().highlighted).toBe("saved:Parvus");
  });

  it.each([
    ["Delete", mockedIpc.deleteSavedSystem],
    ["Export…", mockedIpc.exportSavedSystem],
  ])("leaves the list when its file is gone and %s is refused", async (button, command) => {
    await openSaved();
    picker().highlight("saved:Parvus");
    questions.mockImplementation(goOn);
    mockedIpc.saveDialog.mockResolvedValue("C:/Parvus.json");
    command.mockRejectedValue({ kind: "op", message: detail("It is gone") });
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([TWIN, EMBERFALL]));
    press(button);
    await until(() => expect(rowKeys(render())).not.toContain("saved:Parvus"));
    expect(render()).toContain("It is gone");
  });

  it("leaves the list when its file is gone and its new name is refused", async () => {
    await openSaved();
    saved().startRename("Parvus", "Parvus");
    mockedIpc.renameSavedSystem.mockRejectedValue({ kind: "op", message: detail("It is gone") });
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([TWIN, EMBERFALL]));
    await renameSystem("Ash");
    expect(rowKeys(render())).not.toContain("saved:Parvus");
    expect(saved().renaming?.failed).toBe("It is gone");
  });

  it("is shown again once it is renamed or replaced, and isn't placed as it was", async () => {
    const systems = [
      { node: placedNode(9, -50, -20), details: systemDetails({ id: 9 }), roll: null },
    ];
    mockedIpc.showSavedSystem.mockResolvedValue(systems);
    await openSaved();
    picker().highlight("saved:Parvus");
    await until(() => expect(shownNow(picker())).not.toBeNull());

    const again = later<PlacedSystem[]>();
    mockedIpc.showSavedSystem.mockReturnValueOnce(again.promise);
    mockedIpc.renameSavedSystem.mockResolvedValue();
    saved().startRename("Parvus", "Parvus");
    await renameSystem("Ash");
    expect(shownNow(picker())).toBeNull();
    const placed = picker().place();
    await flush();
    expect(mockedIpc.addSavedSystem).not.toHaveBeenCalled();
    again.land(systems);
    expect(await placed).toBe(true);
    expect(mockedIpc.showSavedSystem).toHaveBeenCalledTimes(2);

    await openSaved();
    picker().highlight("saved:Parvus");
    await until(() => expect(shownNow(picker())).not.toBeNull());
    mockedIpc.saveSystem.mockResolvedValue(PARVUS);
    mockedIpc.previewSavedSystem.mockResolvedValue({
      name: PARVUS.name,
      summary: PARVUS.summary,
      left: [],
    });
    mockedIpc.getSystemDetails.mockResolvedValue([systemDetails({ id: 1 })]);
    useSaveSystemStore.getState().openFor(1);
    await until(() => expect(useSaveSystemStore.getState().kept.kind).toBe("ready"));
    const seen = mockedIpc.showSavedSystem.mock.calls.length;
    await useSaveSystemStore.getState().save("Parvus");
    await until(() => expect(mockedIpc.showSavedSystem).toHaveBeenCalledTimes(seen + 1));
  });

  it("is exported under its name", async () => {
    await openSaved();
    picker().highlight("saved:Parvus");
    mockedIpc.saveDialog.mockResolvedValue("C:/Parvus.json");
    mockedIpc.exportSavedSystem.mockResolvedValue();
    press("Export…");
    await until(() =>
      expect(mockedIpc.exportSavedSystem).toHaveBeenCalledWith("Parvus", "C:/Parvus.json"),
    );
    expect(mockedIpc.saveDialog.mock.calls[0][0]?.defaultPath).toBe("Parvus.json");
  });

  it("is renamed in a dialog, which keeps a refused name with why", async () => {
    const dialog = () => drawnBy(() => renderToStaticMarkup(<RenameSystemDialog />));
    const submit = () =>
      (
        lastDrawn(({ type }) => type === "form", "the form") as { onSubmit(e: unknown): void }
      ).onSubmit({ preventDefault: vi.fn() });
    await openSaved();
    picker().highlight("saved:Parvus");
    press("Rename");
    dialog();
    expect(drawnField(NameInput, "Name").value).toBe("Parvus");

    mockedIpc.renameSavedSystem.mockRejectedValueOnce({
      kind: "op",
      message: detail("You already have a system called Emberfall."),
    });
    await renameSystem("Emberfall");
    expect(dialog()).toContain("You already have a system called Emberfall.");

    mockedIpc.renameSavedSystem.mockResolvedValue();
    mockedIpc.getSavedSystems.mockResolvedValue(savedList([{ ...PARVUS, name: { Typed: "Ash" } }]));
    await renameSystem(" Ash ");
    expect(mockedIpc.renameSavedSystem).toHaveBeenLastCalledWith("Parvus", "Ash");
    expect(dialog()).toBe("");
    expect(shown(render())).toContain("Ash");
    expect(picker().highlighted).toBe("saved:Parvus");

    press("Rename");
    dialog();
    submit();
    expect(saved().renaming).toBeNull();
    expect(mockedIpc.renameSavedSystem).toHaveBeenCalledTimes(2);
  });
});
