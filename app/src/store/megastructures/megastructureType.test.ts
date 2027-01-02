import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import {
  inRows,
  megastructureSummary,
  megastructureTypeView,
  systemDetails,
} from "../../test/builders";
import { flush } from "../../test/flush";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { useDetailsStore } from "../detailsStore";
import { openFixtureSave } from "../editorFixture";
import { armGameData, loadGameData, releaseGameData, SUMMARY } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { useMegastructureTypeChoices, useMegastructureTypeField } from "./megastructureType";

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

it("asks for the names of what it offers, and words every stage by them only once all are here", async () => {
  await openFixtureSave();
  await loadGameData();
  mockedIpc.getMegastructureTypeChoices.mockResolvedValue(MORE);
  const types = MORE.map((key, i) =>
    megastructureTypeView(key, { upgrade_from: i === 0 ? [] : [MORE[i - 1]] }),
  );
  useGameDataStore.setState({
    megastructureTypes: inRows(new Map(types.map((type) => [type.key, type])), [
      [["build", ...MORE]],
    ]),
    // The page asks for its own type's name before the field asks for the rest.
    names: new Map([["dyson_swarm_2", "Dyson Swarm: Array"]]),
  });
  const details = systemDetails({
    id: 1,
    megastructures: [megastructureSummary({ id: 16, kind: "dyson_swarm_2" })],
  });
  useDetailsStore.setState({ details: new Map([[1, details]]) });
  let answer: (names: Record<string, string>) => void = () => undefined;
  mockedIpc.getNames.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));

  const { render } = hookHost(() => useMegastructureTypeField(16)?.choices.map((c) => c.label));
  render();
  await flush();
  render();
  const plain = [
    "Dyson Swarm — Stage 1 of 3",
    "Dyson Swarm — Stage 2 of 3",
    "Dyson Swarm — Stage 3 of 3: Finished",
  ];
  expect(render()).toEqual(plain);
  expect(mockedIpc.getNames).toHaveBeenLastCalledWith(["dyson_swarm_1", "dyson_swarm_3"]);

  // The game names no first stage.
  answer({ dyson_swarm_3: "Dyson Swarm" });
  await flush();
  render();
  const worded = [
    "Dyson Swarm — Stage 1 of 3",
    "Dyson Swarm — Stage 2 of 3: Array",
    "Dyson Swarm — Stage 3 of 3: Finished",
  ];
  expect(render()).toEqual(worded);

  useGameDataStore.setState({ status: "loading" });
  expect(render()).toEqual(worded);
});
