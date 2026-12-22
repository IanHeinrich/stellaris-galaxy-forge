import { afterEach, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../lib/capabilities";
import { empireGroups } from "../lib/browserRows";
import { showText, t } from "../lib/i18n";
import { ENGLISH_TAG } from "../lib/i18n/catalogue";
import { PSEUDO } from "../lib/i18n/pseudo";
import { byId, countryNode, systemNode } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { rowLookups } from "./browserRows";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { editResult } from "./fixture";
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

it("a system given to another empire changes its owner and both empires' counts", async () => {
  const system = systemNode({ id: 1, owner: 0 });
  const from = countryNode({ id: 0, system_count: 3 });
  const to = countryNode({ id: 7, system_count: 1 });
  useFileSessionStore.setState({ capabilities: SAVE_CAPABILITIES });
  useGalaxyStore.setState({
    systems: byId(system),
    countries: new Map([from, to].map((c) => [c.id, c])),
  });
  const counts = () => {
    const { countries, systems } = useGalaxyStore.getState();
    const groups = empireGroups(
      countries,
      new Map(),
      rowLookups(systems, new Map()),
      currentOwnership(),
    );
    return groups.flatMap((group) => group.rows.map((row) => [row.id, row.systemCount]));
  };
  expect(currentOwnership().owners.get(1)).toBe(0);
  expect(counts()).toEqual([
    [0, 3],
    [7, 1],
  ]);

  mockedIpc.applyOp.mockResolvedValue(
    editResult({
      delta: {
        systems: [{ ...system, owner: 7 }],
        countries: [
          { ...from, system_count: 2 },
          { ...to, system_count: 2 },
        ],
      },
    }),
  );
  await useEditorStore.getState().applyOp({ type: "SetSystemOwner", system: 1, country: 7 });

  expect(currentOwnership().owners.get(1)).toBe(7);
  expect(new Map(counts() as [number, number][])).toEqual(
    new Map([
      [0, 2],
      [7, 2],
    ]),
  );
});
