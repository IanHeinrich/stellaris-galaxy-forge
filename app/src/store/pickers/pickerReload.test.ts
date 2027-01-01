import { beforeEach, describe, expect, it } from "vitest";

import type { CivicView } from "../../generated/CivicView";
import type { EthicView } from "../../generated/EthicView";
import type { FlagRow } from "../../generated/FlagRow";
import type { StrategicResourceView } from "../../generated/StrategicResourceView";
import type { PickTarget } from "../../lib/details/picker";
import { valueOf, type Read } from "../../lib/read";
import {
  governmentView,
  leaderTraitView,
  leaderView,
  name,
  planetPage,
  speciesTraitView,
  speciesView,
} from "../../test/builders";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { pickerTarget } from "../../test/pickerTarget";
import { until } from "../../test/wait";
import { bindStores } from "../bindStores";
import { useAnomalyPickerStore } from "../bodies/anomalyPickerStore";
import { useDepositPickerStore } from "../bodies/depositPickerStore";
import { useDigSitePickerStore } from "../bodies/digSitePickerStore";
import { useModifierPickerStore } from "../bodies/modifierPickerStore";
import { useCivicPickerStore } from "../empires/civicPickerStore";
import { useEthicPickerStore } from "../empires/ethicPickerStore";
import { useRelicPickerStore } from "../empires/relicPickerStore";
import { useResourcePickerStore } from "../empires/resourcePickerStore";
import { modifierChoice } from "../fixtures/planet";
import { listeners, loadGameData } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { useLeaderPickerStore } from "../leaders/leaderPickerStore";
import { useSpeciesTraitPickerStore, useTraitPickerStore } from "../leaders/traitPickerStore";
import { pickers } from "../resetScopes.file";
import { resetStores } from "../storeFixture";
import { useFlagPickerStore } from "./flagPickerStore";
import type { PickerState } from "./pickerSlice";
import { useSystemModifierPickerStore } from "./systemModifierPickerStore";

bindStores();

/** One picker open on a target of its own. */
interface Case {
  picker: string;
  store: { getState(): Pick<PickerState<string, unknown, never>, "close" | "setQuery"> };
  open(): Promise<void>;
  /** Makes the game's files offer one thing, called `row`. */
  offer(row: string): void;
  /** What the picker lists. */
  listed(): string[] | undefined;
}

/** `open` and `listed` of `store`, whose choices `nameOf` names. */
function on<T, G extends PickTarget>(
  store: { getState(): Pick<PickerState<never, T, G>, "open" | "choices"> },
  target: G,
  nameOf: (choice: T) => string,
): Pick<Case, "open" | "listed"> {
  return {
    open: () => store.getState().open(target),
    listed: () => valueOf(store.getState().choices as Read<T[]>)?.map(nameOf),
  };
}

const BODY = pickerTarget(planetPage({ id: 40, class: "pc_barren", size: 12 }));
const EMPIRE = { key: "empire:0", country: 0, view: governmentView() };
const named = (choice: { name: string }) => choice.name;

const civic = (row: string): CivicView => ({
  key: "civic",
  name: row,
  effects: [],
  description: null,
  icon: null,
  origin: false,
  corporate: false,
  gestalt: false,
  locked: false,
  start_effects: false,
  seat: null,
  source: null,
});
const ethic = (row: string): EthicView => ({
  key: "ethic",
  name: row,
  description: null,
  icon: null,
  cost: 1,
  axis: "axis",
  regular: null,
  fanatic: null,
  gestalt: false,
  source: null,
});
const resource = (row: string): StrategicResourceView => ({
  key: "resource",
  name: row,
  icon: null,
  max: null,
  source: null,
});
const flag = (row: string): FlagRow => ({
  level: "system",
  name: "flag",
  label: row,
  set: true,
  template: null,
  sources: ["vanilla"],
});

const CASES: Case[] = [
  {
    picker: "anomaly",
    store: useAnomalyPickerStore,
    ...on(useAnomalyPickerStore, BODY, named),
    offer: (row) =>
      mockedIpc.getAnomalyChoices.mockResolvedValue([
        { key: "anomaly", name: row, level: 2, description: null, usual: true },
      ]),
  },
  {
    picker: "civic",
    store: useCivicPickerStore,
    ...on(useCivicPickerStore, EMPIRE, named),
    offer: (row) => mockedIpc.getCivics.mockResolvedValue([civic(row)]),
  },
  {
    picker: "relic",
    store: useRelicPickerStore,
    ...on(
      useRelicPickerStore,
      { key: "relics:0", country: 0, view: { held: [], elsewhere: [], effects: [] } },
      named,
    ),
    offer: (row) =>
      mockedIpc.getRelicDefs.mockResolvedValue([
        {
          key: "relic",
          name: row,
          description: null,
          icon: null,
          event_bound: false,
          source: null,
        },
      ]),
  },
  {
    picker: "deposit",
    store: useDepositPickerStore,
    ...on(useDepositPickerStore, BODY, (choice) => choice.key),
    offer: (row) =>
      mockedIpc.getDepositChoices.mockResolvedValue([
        {
          key: row,
          family: "d_energy",
          amount: 1,
          category: "Energy",
          usual: true,
          description: null,
          event_only: false,
        },
      ]),
  },
  {
    picker: "dig site",
    store: useDigSitePickerStore,
    ...on(useDigSitePickerStore, BODY, named),
    offer: (row) =>
      mockedIpc.getDigSiteChoices.mockResolvedValue([
        {
          key: "site",
          name: row,
          description: null,
          difficulty: 1,
          stages: 3,
          rolled: true,
          offered: true,
        },
      ]),
  },
  {
    picker: "ethic",
    store: useEthicPickerStore,
    ...on(useEthicPickerStore, EMPIRE, named),
    offer: (row) => mockedIpc.getEthics.mockResolvedValue([ethic(row)]),
  },
  {
    picker: "flag",
    store: useFlagPickerStore,
    ...on(
      useFlagPickerStore,
      { key: "brush", level: "system" as const, choose: () => undefined },
      (choice) => choice.label,
    ),
    offer: (row) => mockedIpc.searchFlags.mockResolvedValue([flag(row)]),
  },
  {
    picker: "leader",
    store: useLeaderPickerStore,
    ...on(
      useLeaderPickerStore,
      { key: "empire:0", country: 0, edits: 0 },
      (choice) => choice.name.key,
    ),
    offer: (row) =>
      mockedIpc.getLeaderCandidates.mockResolvedValue({
        leaders: [leaderView({ name: name(row) })],
      } as never),
  },
  {
    picker: "modifier",
    store: useModifierPickerStore,
    ...on(useModifierPickerStore, BODY, (choice) => choice.view.name),
    offer: (row) => mockedIpc.getModifierChoices.mockResolvedValue([modifierChoice("mod", row)]),
  },
  {
    picker: "resource",
    store: useResourcePickerStore,
    ...on(useResourcePickerStore, { key: "empire:0", shown: [], choose: () => undefined }, named),
    offer: (row) => mockedIpc.getStrategicResources.mockResolvedValue([resource(row)]),
  },
  {
    picker: "species trait",
    store: useSpeciesTraitPickerStore,
    ...on(useSpeciesTraitPickerStore, { key: "species:5", species: speciesView() }, named),
    offer: (row) => mockedIpc.getSpeciesTraits.mockResolvedValue([speciesTraitView("trait", row)]),
  },
  {
    picker: "system modifier",
    store: useSystemModifierPickerStore,
    ...on(
      useSystemModifierPickerStore,
      { key: "system:3", system: 3, name: "Sol", modifiers: [] },
      (choice) => choice.view.name,
    ),
    offer: (row) =>
      mockedIpc.getSystemModifierChoices.mockResolvedValue([modifierChoice("mod", row)]),
  },
  {
    picker: "leader trait",
    store: useTraitPickerStore,
    ...on(useTraitPickerStore, { key: "leader:14", leader: leaderView(), country: 0 }, named),
    offer: (row) => mockedIpc.getLeaderTraits.mockResolvedValue([leaderTraitView("trait", row)]),
  },
];

/** A file behind the game data has changed, which the watcher tells of. */
function changeFile(): void {
  const { version, watching, watchReason: reason } = useGameDataStore.getState();
  listeners.changed!({
    registries: ["edited"],
    version: version + 1,
    watch: { watching, paused: false, reason },
    hot_file: null,
    hot_count: 0,
  });
}

beforeEach(() => {
  resetStores();
  mockedIpc.getFlagGroups.mockResolvedValue([]);
  mockedIpc.getParagons.mockResolvedValue([]);
  mockedIpc.getDepositTypes.mockResolvedValue([]);
  mockedIpc.gameDataSummary.mockResolvedValue(null);
});

it("has a case here for every picker of a page", () => {
  expect(new Set(CASES.map(({ store }) => store))).toEqual(new Set(pickers()));
});

describe.each(CASES)("the $picker picker", ({ store, open, offer, listed }) => {
  /** Opens it on a list of the one row Old. */
  async function opened(): Promise<void> {
    await loadGameData();
    offer("Old");
    changeFile();
    await flush();
    await open();
    await until(() => expect(listed()).toEqual(["Old"]));
  }

  it("stays open through a reload with what was typed, and lists what the files now hold", async () => {
    await opened();
    store.getState().setQuery("e");
    offer("New");
    changeFile();
    expect(listed(), "the last list stays until the new one lands").toEqual(["Old"]);
    await until(() => expect(listed()).toEqual(["New"]));
    expect(store.getState()).toMatchObject({ query: "e" });
  });

  it("lists what the files now hold when opened after a reload", async () => {
    await opened();
    store.getState().close();
    offer("New");
    changeFile();
    await open();
    await until(() => expect(listed()).toEqual(["New"]));
    store.getState().close();
    await open();
    expect(listed()).toEqual(["New"]);
  });
});
