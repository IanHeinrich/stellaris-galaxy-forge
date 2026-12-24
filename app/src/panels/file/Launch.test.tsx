import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { bindStores } from "../../store/bindStores";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useOpenScreenStore } from "../../store/openScreenStore";
import { useRecentsStore } from "../../store/recentsStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { recentKey } from "../../lib/openRows";
import { backupRow, detail } from "../../test/builders";
import { buttonIn, shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { Launch } from "./Launch";

const PATH = "C:/saves/terran/2206.11.16.sav";
const WHY = "This save is damaged or incomplete.";
const OFFER = "You can restore a backup of this file, or open one as a copy. Show backups";

bindStores();

const session = () => useFileSessionStore.getState();
const screen = () => shown(renderToStaticMarkup(<Launch />));

beforeEach(() => {
  vi.clearAllMocks();
  resetStores();
  armSession();
  useRecentsStore.setState({ recents: [] });
  useGameDataStore.setState({ startup: "ready", status: "ready" });
  mockedIpc.openDocument.mockRejectedValue({ kind: "format", message: detail(WHY) });
  mockedIpc.openAsScenario.mockRejectedValue({ kind: "format", message: detail(WHY) });
});

describe("a file that didn't open", () => {
  it("says which and why, and offers no backups when it has none that can be read", async () => {
    mockedIpc.listBackups.mockResolvedValue([backupRow([], { holds: { kind: "unreadable" } })]);
    await session().openSave(PATH);
    await until(() => expect(mockedIpc.listBackups).toHaveBeenCalledWith(PATH));

    expect(screen()).toContain(`Couldn't open 2206.11.16.sav. ${WHY}`);
    expect(screen()).not.toContain("Show backups");
  });

  it.each([
    ["as a save", () => session().openSave(PATH)],
    ["as a scenario", () => session().openScenarioFrom(PATH)],
  ])("shows its backups, opened %s", async (_, open) => {
    mockedIpc.listBackups.mockResolvedValue([backupRow()]);
    await open();
    await until(() => expect(screen()).toContain(`${WHY} ${OFFER}`));

    buttonIn(<Launch />, "Show backups")?.props.onClick();

    expect(useRecentsStore.getState().recents).toMatchObject([
      { kind: "save", path: PATH, title: "2206.11.16.sav" },
    ]);
    expect(useOpenScreenStore.getState()).toMatchObject({
      tab: "recent",
      selected: recentKey(PATH),
      backupsWanted: PATH,
    });
  });
});
