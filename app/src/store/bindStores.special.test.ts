import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { bindStores } from "./bindStores";
import { OPEN_RESULT } from "./fixture";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { armGameData, releaseGameData } from "./gameDataFixture";

bindStores();
beforeEach(armGameData);
afterEach(releaseGameData);

it("asks for the names of the special systems' initializers as they land", async () => {
  useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
  await useGameDataStore.getState().load();
  await until(() => expect(mockedIpc.getNames).toHaveBeenCalledWith(["special_init_01_NAME"]));
  expect(useGameDataStore.getState().names.has("special_init_01_NAME")).toBe(true);
});
