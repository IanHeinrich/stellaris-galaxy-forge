import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());

import { flush } from "../test/flush";
import { hookHost } from "../test/hookHost";
import { mockedIpc } from "../test/ipc";
import { armGameData, releaseGameData, SUMMARY } from "./gameDataFixture";
import { useGameDataStore } from "./gameDataStore";
import { useMegastructureTypeChoices } from "./megastructureType";

const SWARMS = ["dyson_swarm_1", "dyson_swarm_2"];
const MORE = [...SWARMS, "dyson_swarm_3"];
const load = () => useGameDataStore.getState().load();

beforeEach(async () => {
  armGameData();
  mockedIpc.getMegastructureTypeChoices.mockResolvedValue(SWARMS);
  await load();
});
afterEach(releaseGameData);

it("offers what it did until the choices are read again", async () => {
  let [id, kind] = [16, "dyson_swarm_1"];
  const { render } = hookHost(() => useMegastructureTypeChoices(id, kind));
  expect(render()).toEqual([]);
  await flush();
  expect(render()).toEqual(SWARMS);

  mockedIpc.getMegastructureTypeChoices.mockResolvedValue(MORE);
  useGameDataStore.setState({ status: "loading" });
  expect(render()).toEqual(SWARMS);
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.loadGameData.mockResolvedValue({ ...SUMMARY, generation: SUMMARY.generation + 1 });
  await load();
  expect(render()).toEqual(SWARMS);
  await flush();
  expect(render()).toEqual(MORE);

  mockedIpc.getMegastructureTypeChoices.mockResolvedValue(SWARMS);
  kind = "dyson_swarm_2";
  expect(render()).toEqual(MORE);
  await flush();
  expect(render()).toEqual(SWARMS);

  id = 17;
  expect(render()).toEqual([]);
});
