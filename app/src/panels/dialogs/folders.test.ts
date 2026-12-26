import { beforeEach, describe, expect, it } from "vitest";

import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { detail } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { stubPrefs } from "../../test/prefs";
import { until } from "../../test/wait";
import { locateInstall, locateUserDir } from "./folders";

const gameData = () => useGameDataStore.getState();
const WRONG = "D:/Games";

beforeEach(() => {
  stubPrefs();
  useGameDataStore.setState({ ...useGameDataStore.getInitialState() });
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  mockedIpc.open.mockResolvedValue(WRONG);
});

describe("picking the install", () => {
  it("says at once when the folder isn't one", async () => {
    mockedIpc.loadGameData.mockRejectedValue({
      kind: "game_data",
      message: detail("no Stellaris install at D:/Games"),
    });
    locateInstall();
    await until(() => expect(gameData().status).toBe("error"));
    expect(gameData().error).toBe("no Stellaris install at D:/Games");
  });

  it("changes nothing when no folder is picked", async () => {
    mockedIpc.open.mockResolvedValue(null);
    locateInstall();
    await until(() => expect(mockedIpc.open).toHaveBeenCalled());
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();
  });
});

it("a picker that fails says why", async () => {
  mockedIpc.open.mockRejectedValue({ kind: "io", message: detail("no picker") });
  locateUserDir();
  await until(() => expect(useFileSessionStore.getState().error).toBe("no picker"));
});
