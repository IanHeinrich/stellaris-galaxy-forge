import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { GameDataSummary } from "../generated/GameDataSummary";

vi.mock("../api/ipc");
vi.mock("../api/events");
vi.mock("../lib/visual/textures", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/visual/textures")>();
  return { ...actual, clearTextures: vi.fn() };
});

import { useGameDataStore } from "./gameDataStore";
import { armGameData, listeners, releaseGameData, SUMMARY } from "./gameDataFixture";
import { useLanguageStore } from "./languageStore";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";

const data = () => useGameDataStore.getState();
const lastLanguage = () => mockedIpc.loadGameData.mock.lastCall?.[2];

beforeEach(() => {
  armGameData();
  useLanguageStore.getState().choose(null);
  mockedIpc.stellarisLanguage.mockResolvedValue(null);
  mockedIpc.loadGameData.mockImplementation(async (_install, _userDir, language) => ({
    ...SUMMARY,
    language: language ?? "english",
  }));
});
afterEach(() => {
  useLanguageStore.getState().choose(null);
  releaseGameData();
});

describe("the language game data is read in", () => {
  it("is the one Stellaris is set to, read for the install and user folder the load uses", async () => {
    mockedIpc.stellarisLanguage.mockResolvedValue("russian");
    useGameDataStore.setState({ userDir: "E:/Paradox/Stellaris" });
    await data().load("D:/Games/Stellaris");
    expect(mockedIpc.stellarisLanguage).toHaveBeenLastCalledWith(
      "D:/Games/Stellaris",
      "E:/Paradox/Stellaris",
    );
    expect(lastLanguage()).toBe("russian");
    expect(data().language).toBe("russian");
  });

  it("is the system's when Stellaris names none, and English when the system's isn't shipped", async () => {
    await data().load();
    expect(lastLanguage()).toBe("english");
  });

  it("is the player's pick over Stellaris's, remembered, and loaded again at once", async () => {
    mockedIpc.stellarisLanguage.mockResolvedValue("russian");
    await data().load();
    await data().chooseLanguage("german");
    expect(lastLanguage()).toBe("german");
    expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(2);
    expect(listeners.storage.get("sgf.language")).toBe('"german"');

    await data().chooseLanguage(null);
    expect(lastLanguage()).toBe("russian");
    expect(listeners.storage.get("sgf.language")).toBe("null");
  });

  it("loads nothing again when the pick names the language already loaded", async () => {
    await data().load();
    await data().chooseLanguage("english");
    expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(1);
  });

  it("loads nothing when game data is not loaded, and the next load takes the pick", async () => {
    await data().chooseLanguage("polish");
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();
    await data().load();
    expect(lastLanguage()).toBe("polish");
  });

  it("a pick made while a load is out loads again in it once that load lands", async () => {
    let finish: (summary: GameDataSummary) => void = () => {};
    mockedIpc.loadGameData.mockImplementationOnce(
      () =>
        new Promise<GameDataSummary>((resolve) => {
          finish = resolve;
        }),
    );
    const loading = data().load();
    await until(() => expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(1));
    await data().chooseLanguage("french");
    finish(SUMMARY);
    await loading;
    expect(mockedIpc.loadGameData).toHaveBeenCalledTimes(2);
    expect(lastLanguage()).toBe("french");
    expect(data().language).toBe("french");
  });

  it("adopts the language of game data the backend already holds, and loads again for a pick", async () => {
    mockedIpc.stellarisLanguage.mockResolvedValue("russian");
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, language: "russian" });
    listeners.storage.set("sgf.installPath", "D:/Games/Stellaris");
    await data().start();
    expect(mockedIpc.stellarisLanguage).toHaveBeenCalledWith("D:/Games/Stellaris", undefined);
    expect(data().language).toBe("russian");
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();

    await data().chooseLanguage("english");
    expect(lastLanguage()).toBe("english");
  });

  it("loads held game data again when it is in a language other than the one chosen", async () => {
    mockedIpc.gameDataSummary.mockResolvedValue({ ...SUMMARY, language: "russian" });
    useLanguageStore.getState().choose("german");
    await data().start();
    await until(() => expect(lastLanguage()).toBe("german"));
  });

  it("follows Stellaris's setting for a new user folder while game data is off", async () => {
    mockedIpc.isUserDir.mockResolvedValue(true);
    mockedIpc.stellarisLanguage.mockResolvedValue("polish");
    await data().chooseUserDir("E:/Paradox/Stellaris");
    await until(() => expect(useLanguageStore.getState().language).toBe("polish"));
    expect(mockedIpc.stellarisLanguage).toHaveBeenLastCalledWith(undefined, "E:/Paradox/Stellaris");
    expect(mockedIpc.loadGameData).not.toHaveBeenCalled();
  });

  it("falls back as though unset when Stellaris's setting can't be read", async () => {
    mockedIpc.stellarisLanguage.mockRejectedValue({ kind: "internal", message: "no file" });
    await data().load();
    expect(lastLanguage()).toBe("english");
    expect(data().status).toBe("ready");
  });
});
