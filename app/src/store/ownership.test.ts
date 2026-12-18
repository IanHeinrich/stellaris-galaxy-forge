import { afterEach, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { SCENARIO_CAPABILITIES } from "../lib/capabilities";
import { showText, t } from "../lib/i18n";
import { ENGLISH_TAG } from "../lib/i18n/catalogue";
import { PSEUDO } from "../lib/i18n/pseudo";
import { byId, systemNode } from "../test/builders";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { currentOwnership, subscribeOwnership } from "./ownership";
import { resetStores } from "./storeFixture";

afterEach(() => {
  showText(ENGLISH_TAG, null);
  resetStores();
});

it("a marauder clan is named in the language shown, and who follows it is told of a change", () => {
  const home = systemNode({ id: 1, marauder: { home: 1 } });
  useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
  useGalaxyStore.setState({ systems: byId(home) });
  const label = () => [...currentOwnership().table.values()].map((owner) => owner.label);
  expect(label()).toEqual(["Marauder clan 1"]);

  let told = 0;
  const stop = subscribeOwnership(() => told++);
  showText(PSEUDO, null);
  stop();
  expect(told).toBe(1);
  expect(label()).toEqual([t("edits.ownership.marauder_clan", { clan: "1" })]);
});
