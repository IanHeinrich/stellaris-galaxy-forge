import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import type { PlanetLandscapeChoice } from "../../generated/PlanetLandscapeChoice";
import { valueOf, WAITING } from "../../lib/read";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { armGameData, releaseGameData } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { useRegistry, useShownRegistry } from "./registryReads";

const landscape = (key: string): PlanetLandscapeChoice => ({
  landscape: key,
  label: key,
  classes: [],
});
const OLD = [landscape("old")];
const NEW = [landscape("new")];

beforeEach(armGameData);
afterEach(releaseGameData);

it("a page finds what the list had until the new one is read, and a picker waits for it", async () => {
  const shown = hookHost(() => useShownRegistry("planetLandscapes"));
  const found = () => {
    const find = valueOf(shown.render());
    return find === null
      ? null
      : [...OLD, ...NEW].filter((one) => find((l) => l.landscape === one.landscape));
  };
  const picker = hookHost(() => useRegistry("planetLandscapes"));
  mockedIpc.getPlanetLandscapes.mockResolvedValue(OLD);
  await useGameDataStore.getState().load();
  expect(found()).toBeNull();
  await until(() => expect(found()).toEqual(OLD));

  mockedIpc.getPlanetLandscapes.mockResolvedValue(NEW);
  await useGameDataStore.getState().load();
  expect(found()).toEqual(OLD);
  await until(() => expect(found()).toEqual(NEW));

  await useGameDataStore.getState().load();
  expect(picker.render()).toEqual(WAITING);
  expect(found()).toEqual(NEW);

  await useGameDataStore.getState().unload();
  expect(found()).toBeNull();
});
