import { beforeEach, describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { SAVED_GROUP, STARS_GROUP } from "../../lib/addSystemRows";
import { dayText } from "../../lib/text";
import { bindStores } from "../../store/bindStores";
import { editResult, SCENARIO_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { useToolStore } from "../../store/toolStore";
import { detail, savedSystem } from "../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../test/drawn";
import { buttons, shown } from "../../test/elements";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { askedTexts, goOn, questions } from "../../test/questions";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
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
  mockedIpc.getSavedSystems.mockResolvedValue([TWIN, EMBERFALL, PARVUS]);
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
    mockedIpc.getSavedSystems.mockResolvedValue([]);
    await openSaved();
    const html = render();
    expect(groupLabels(html)).toContain("My systems");
    expect(shown(html)).toContain("No saved systems yet. Right-click a system on the map");
    expect(buttons(html)).toContain("Import…");

    picker().setGroup(STARS_GROUP);
    expect(buttons(render())).not.toContain("Import…");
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
    mockedIpc.getSavedSystems.mockResolvedValue([PARVUS]);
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
    mockedIpc.getSavedSystems.mockResolvedValue([TWIN, savedSystem("Ash")]);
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
    mockedIpc.getSavedSystems.mockResolvedValue([TWIN, EMBERFALL]);
    press("Delete");
    await until(() =>
      expect(rowKeys(render())).toEqual(["saved:Emberfall", "saved:Twin Lanterns"]),
    );
    expect(mockedIpc.deleteSavedSystem).toHaveBeenCalledExactlyOnceWith("Parvus");
    expect(picker()).toMatchObject({ pinned: [], highlighted: "saved:Twin Lanterns" });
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
    await saved().rename("Emberfall");
    expect(dialog()).toContain("You already have a system called Emberfall.");

    mockedIpc.renameSavedSystem.mockResolvedValue();
    mockedIpc.getSavedSystems.mockResolvedValue([{ ...PARVUS, name: { Typed: "Ash" } }]);
    await saved().rename(" Ash ");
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
