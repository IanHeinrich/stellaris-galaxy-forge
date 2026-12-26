import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());

import type { PlanetLandscapeChoice } from "../generated/PlanetLandscapeChoice";
import { ready, WAITING } from "../lib/read";
import { hookHost } from "../test/hookHost";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { armGameData, releaseGameData } from "./gameDataFixture";
import { useGameDataStore } from "./gameDataStore";
import { useRegistry, useShownRegistry } from "./registryReads";

const landscape = (key: string) => ({ key }) as unknown as PlanetLandscapeChoice;
const OLD = [landscape("old")];
const NEW = [landscape("new")];

beforeEach(armGameData);
afterEach(releaseGameData);

it("a page shows the list it had until the new one is read, and a picker waits for it", async () => {
  const page = hookHost(() => useShownRegistry("planetLandscapes"));
  const picker = hookHost(() => useRegistry("planetLandscapes"));
  mockedIpc.getPlanetLandscapes.mockResolvedValue(OLD);
  await useGameDataStore.getState().load();
  expect(page.render()).toEqual(WAITING);
  await until(() => expect(page.render()).toEqual(ready(OLD)));

  mockedIpc.getPlanetLandscapes.mockResolvedValue(NEW);
  await useGameDataStore.getState().load();
  expect(page.render()).toEqual(ready(OLD));
  await until(() => expect(page.render()).toEqual(ready(NEW)));

  await useGameDataStore.getState().load();
  expect(picker.render()).toEqual(WAITING);
  expect(page.render()).toEqual(ready(NEW));

  await useGameDataStore.getState().unload();
  expect(page.render()).toEqual(WAITING);
});
