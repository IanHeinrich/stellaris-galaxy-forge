import { beforeEach, describe, expect, it, vi } from "vitest";

import type { EntityAddr } from "../../generated/EntityAddr";
import type { EntityKind } from "../../generated/EntityKind";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { WormholeSummary } from "../../generated/WormholeSummary";
import {
  detail,
  fleetSummary,
  megastructureSummary,
  planetPage,
  planetSummary,
  speciesView,
  systemDetails,
} from "../../test/builders";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { useDetailsStore } from "../detailsStore";
import { editor, openFixtureSave, openFixtureScenario } from "../editorFixture";
import { editResult, entityView } from "../fixture";
import { loadGameData } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import {
  ambientObjectEntry,
  bodyEntry,
  fleetEntry,
  megastructureEntry,
  starbaseEntry,
  useInspectorStore,
  wormholeEntry,
  type Entry,
} from "../inspectorStore";
import { heldPage, readOf, usePageStore } from "../pages/pageStore";

const SYSTEM = 1;
const ROOT: Entry = { ref: { kind: "system", id: SYSTEM }, label: "Alpha Centauri" };
const COUNTRY: Entry = { ref: { kind: "country", id: 3 }, label: "Yongarim" };
const GONE = { kind: "not_found", message: detail("gone") };

const pages = () => usePageStore.getState();
const stack = () => useInspectorStore.getState().stack;
const show = (...above: Entry[]) => useInspectorStore.setState({ stack: [ROOT, ...above] });

/**
 * Undoes an edit that wrote `addrs`, and lets what it stales be read again. The core names systems,
 * planets, countries, megastructures, leaders, species, fleets and ships, and no other kind.
 */
async function undo(...addrs: EntityAddr[]): Promise<void> {
  mockedIpc.undo.mockResolvedValueOnce(editResult({ touched_entities: addrs }));
  await editor().undo();
  await flush();
}

beforeEach(async () => {
  vi.clearAllMocks();
  await openFixtureSave();
  pages().clear();
});

describe("a page named from its system's details", () => {
  const read = (extra: Partial<SystemDetails>) => systemDetails({ id: SYSTEM, ...extra });

  it.each<[string, Entry, SystemDetails]>([
    [
      "megastructure",
      megastructureEntry(16, "Dyson Swarm"),
      read({ megastructures: [megastructureSummary({ id: 16, kind: "dyson_swarm_2" })] }),
    ],
    ["fleet", fleetEntry(16, "Scouts"), read({ fleets_present: [fleetSummary({ id: 16 })] })],
    ["starbase", starbaseEntry(SYSTEM, 16, "Sol Station"), read({})],
    ["ambient object", ambientObjectEntry(SYSTEM, 16, "Gate"), read({})],
  ])("has them read again after an undo for a %s, under another page too", async (_, page, was) => {
    const now = { ...was, planets: [planetSummary({ id: 99 })] };
    mockedIpc.getSystemDetails.mockResolvedValue([now]);
    useDetailsStore.setState({ details: new Map([[SYSTEM, was]]) });
    useInspectorStore.setState({
      stack: [{ ref: { kind: "galaxy" }, label: "Galaxy" }, page, COUNTRY],
    });

    mockedIpc.undo.mockResolvedValueOnce(editResult({ details_stale: [SYSTEM] }));
    await editor().undo();
    await until(() => expect(useDetailsStore.getState().details.get(SYSTEM)).toBe(now));
    expect(mockedIpc.getSystemDetails.mock.calls).toEqual([[[SYSTEM]]]);
  });

  it("asks for none that the page has nothing to do with", async () => {
    useDetailsStore.setState({ details: new Map([[2, systemDetails({ id: 2 })]]) });
    show(megastructureEntry(16, "Dyson Swarm"));
    useDetailsStore.getState().invalidateAll();
    await flush();
    expect(useDetailsStore.getState().pending.size).toBe(0);
  });
});

describe("a scenario body's page once its system is read again", () => {
  const TARKIN = 0x40000001;
  const page = bodyEntry(SYSTEM, TARKIN, "Tarkin");
  const read = (...ids: number[]) =>
    systemDetails({ id: SYSTEM, planets: ids.map((id) => planetSummary({ id })) });

  beforeEach(async () => {
    await openFixtureScenario();
    await loadGameData();
    useDetailsStore.setState({ details: new Map([[SYSTEM, read(TARKIN)]]) });
    show(page);
  });

  it("stays through a load of the game data that still has the body", async () => {
    const now = read(TARKIN);
    mockedIpc.getSystemDetails.mockResolvedValue([now]);
    await loadGameData();
    expect(stack()).toEqual([ROOT, page]);
    await until(() => expect(useDetailsStore.getState().details.get(SYSTEM)).toBe(now));
    expect(stack()).toEqual([ROOT, page]);
  });

  it("closes once one without the body has landed", async () => {
    mockedIpc.getSystemDetails.mockResolvedValue([read(TARKIN + 1)]);
    await loadGameData();
    expect(stack()).toEqual([ROOT, page]);
    await until(() => expect(stack()).toEqual([ROOT]));
  });

  it("closes once a load leaves the install without its system's initializer", async () => {
    mockedIpc.getSystemDetails.mockResolvedValue([]);
    await loadGameData();
    expect(stack()).toEqual([ROOT, page]);
    await until(() => expect(stack()).toEqual([ROOT]));
  });

  it("closes once the game data is unloaded", async () => {
    mockedIpc.getSystemDetails.mockResolvedValue([]);
    await useGameDataStore.getState().unload();
    await until(() => expect(stack()).toEqual([ROOT]));
  });
});

describe("a page on something undo took out of the save", () => {
  it.each<[EntityKind, Entry]>([
    ["megastructure", megastructureEntry(16, "Science Nexus")],
    ["fleet", fleetEntry(16, "Ether Drake")],
    ["ship", { ref: { kind: "ship", id: 16 }, label: "Ether Drake" }],
  ])("closes for a %s, with what was opened from it", async (kind, page) => {
    const addr = { kind, id: 16 };
    const list: Entry = {
      ref: { kind: "nodelist", parent: addr, path: ["flags"], of: null },
      label: "Flags",
    };
    show(page, list);
    mockedIpc.getEntity.mockResolvedValue(entityView(kind, { addr }));
    pages().request("view", { addr, path: [] });
    await flush();
    expect(stack()).toEqual([ROOT, page, list]);

    mockedIpc.getEntity.mockRejectedValue(GONE);
    await undo(addr);
    expect(stack()).toEqual([ROOT]);
  });

  it("closes for a planet, and stays while the planet is still there", async () => {
    const planet = bodyEntry(SYSTEM, 99, "New world");
    show(planet);
    mockedIpc.getPlanetPage.mockResolvedValue(planetPage({ id: 99, system: SYSTEM }));
    pages().request("planet", 99);
    await flush();
    await undo({ kind: "planet", id: 99 });
    expect(stack()).toEqual([ROOT, planet]);

    mockedIpc.getPlanetPage.mockRejectedValue(GONE);
    await undo({ kind: "planet", id: 99 });
    expect(stack()).toEqual([ROOT]);
  });

  describe("opened again from a link left behind", () => {
    const addr = { kind: "fleet", id: 21 } as const;
    const ask = { addr, path: [] };
    const fleet = fleetEntry(21, "Scouts");
    const read = () => readOf(heldPage(pages().held, "view", ask));

    beforeEach(async () => {
      show(fleet);
      mockedIpc.getEntity.mockResolvedValue(entityView("fleet", { addr }));
      pages().request("view", ask);
      await flush();
      expect(read().kind).toBe("ready");
      show();
      mockedIpc.getEntity.mockRejectedValue(GONE);
    });

    it("waits, then stays to say it isn't there", async () => {
      await undo(addr);
      useInspectorStore.getState().open(fleet);
      pages().request("view", ask);
      expect(read()).toEqual({ kind: "waiting" });

      await flush();
      expect(read()).toEqual({ kind: "failed", message: "gone" });
      await undo({ kind: "fleet", id: 22 });
      expect(stack()).toEqual([ROOT, fleet]);
    });

    it("shows at once what nothing has changed, and closes once that goes", async () => {
      useInspectorStore.getState().open(fleet);
      expect(read().kind).toBe("ready");

      await undo(addr);
      pages().request("view", ask);
      await flush();
      expect(stack()).toEqual([ROOT]);
    });
  });

  it("stays on a planet whose first read is refused, to say why", async () => {
    const planet = bodyEntry(SYSTEM, 99, "New world");
    show(planet);
    mockedIpc.getPlanetPage.mockRejectedValue(GONE);
    pages().request("planet", 99);
    await flush();
    expect(stack()).toEqual([ROOT, planet]);
  });

  it("closes for a species", async () => {
    const species: Entry = { ref: { kind: "species", id: 5 }, label: "Korinth" };
    show(species);
    mockedIpc.getSpecies.mockResolvedValue(speciesView({ id: 5 }));
    mockedIpc.getSpeciesFace.mockResolvedValue(null);
    pages().request("species", 5);
    await flush();
    mockedIpc.getSpecies.mockRejectedValue(GONE);
    await undo({ kind: "species", id: 5 });
    // The page asks again as it is shown.
    pages().request("species", 5);
    await flush();
    expect(stack()).toEqual([ROOT]);
  });

  it("closes for a wormhole once its system no longer lists it, and only then", () => {
    const hole = { id: 7 } as WormholeSummary;
    const read = (wormholes: WormholeSummary[]) =>
      useDetailsStore.setState({
        details: new Map([[SYSTEM, systemDetails({ id: SYSTEM, wormholes })]]),
      });
    const page = wormholeEntry(SYSTEM, 7, "Wormhole");
    read([hole]);
    show(page);
    read([{ ...hole }]);
    expect(stack()).toEqual([ROOT, page]);
    read([]);
    expect(stack()).toEqual([ROOT]);
  });

  it("closes for a wormhole on its Data and Source tabs, which read no details", async () => {
    const addr = { kind: "wormhole", id: 7 } as const;
    const page = wormholeEntry(SYSTEM, 7, "Wormhole");
    show(page);
    useInspectorStore.setState({ tab: "data" });
    mockedIpc.getEntity.mockResolvedValue(entityView("wormhole", { addr }));
    pages().request("view", { addr, path: [] });
    await flush();
    await undo({ kind: "system", id: 0 });
    expect(stack()).toEqual([ROOT, page]);

    mockedIpc.getEntity.mockRejectedValue(GONE);
    await undo({ kind: "system", id: 0 }, { kind: "system", id: SYSTEM });
    expect(stack()).toEqual([ROOT]);
  });
});
