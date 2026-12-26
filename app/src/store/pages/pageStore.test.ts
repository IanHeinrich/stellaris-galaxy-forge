import { beforeEach, describe, expect, it, vi } from "vitest";

import type { EntityAddr } from "../../generated/EntityAddr";
import type { PlanetPage } from "../../generated/PlanetPage";
import {
  detail,
  leaderView,
  planetPage,
  planetSummary,
  speciesView,
  systemDetails,
} from "../../test/builders";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { classRolls } from "../../test/rolls";
import { later } from "../../test/wait";
import { bindStores } from "../bindStores";
import { useFileSessionStore } from "../fileSessionStore";
import {
  editResult,
  entityAddrOf,
  entitySchema,
  entitySource,
  entityView,
  SYSTEM_SCRIPTS,
} from "../fixture";
import type { AskOf, PageKind } from "./kinds";
import { pagesSettled, readPage, staleAsks } from "./pageFixture";
import { freshAnswer, heldPage, lastAnswer, readOf, usePageStore } from "./pageStore";

bindStores();

const pages = () => usePageStore.getState();
const last = <K extends PageKind>(kind: K, ask: AskOf<K>) => lastAnswer(pages().held, kind, ask);
const at = <K extends PageKind>(kind: K, ask: AskOf<K>) => heldPage(pages().held, kind, ask)?.at;
const touch = (...touched_entities: EntityAddr[]) =>
  pages().noteEdit(editResult({ touched_entities }));

const PLANET = entityAddrOf("planet");
const FLEET = entityAddrOf("fleet");
const view = (addr: EntityAddr, path: string[] = []) => ({ addr, path });
const REFUSED = { kind: "parse", message: detail("no") };

beforeEach(() => {
  vi.clearAllMocks();
  pages().clear();
  mockedIpc.getEntity.mockImplementation(async (addr, path) =>
    entityView(addr.kind, { addr, path }),
  );
  mockedIpc.getEntitySource.mockImplementation(async (addr) => entitySource(addr.kind));
  mockedIpc.getEntitySchema.mockImplementation(async (kind) => entitySchema(kind));
  mockedIpc.getSystemScripts.mockResolvedValue(SYSTEM_SCRIPTS);
});

describe("a request", () => {
  it("reads one level once and answers every later request from what is held", async () => {
    pages().request("view", view(PLANET));
    pages().request("view", view(PLANET));
    expect(at("view", view(PLANET))).toEqual({ kind: "reading" });
    await pagesSettled();

    pages().request("view", view(PLANET));
    expect(mockedIpc.getEntity).toHaveBeenCalledTimes(1);
    expect(at("view", view(PLANET))).toEqual({ kind: "fresh" });
  });

  it("keeps a drilled level beside the root it was drilled from", async () => {
    await readPage("view", view(PLANET));
    await readPage("view", view(PLANET, ["coordinate"]));

    expect(mockedIpc.getEntity.mock.calls).toEqual([
      [PLANET, []],
      [PLANET, ["coordinate"]],
    ]);
    expect(last("view", view(PLANET))?.path).toEqual([]);
    expect(last("view", view(PLANET, ["coordinate"]))?.path).toEqual(["coordinate"]);
  });

  it("reads a source per entity and a schema per kind", async () => {
    for (let i = 0; i < 2; i++) {
      await readPage("source", PLANET);
      await readPage("schema", "planet");
    }
    expect(last("source", PLANET)?.addr).toEqual(PLANET);
    expect(mockedIpc.getEntitySource).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getEntitySchema).toHaveBeenCalledTimes(1);
  });

  it("asks once for a system no script reaches, which is an answer", async () => {
    mockedIpc.getSystemScripts.mockResolvedValue(null);
    await readPage("scripts", 2);
    await readPage("scripts", 2);
    expect(last("scripts", 2)).toBeNull();
    expect(mockedIpc.getSystemScripts).toHaveBeenCalledTimes(1);
  });

  it("keeps why it was refused and reads again only when told to", async () => {
    mockedIpc.getEntity.mockRejectedValueOnce({
      kind: "not_found",
      message: detail("no planet #1207"),
    });
    await readPage("view", view(PLANET));
    await readPage("view", view(PLANET));
    expect(mockedIpc.getEntity).toHaveBeenCalledTimes(1);
    const held = heldPage(pages().held, "view", view(PLANET));
    expect(readOf(held)).toEqual({ kind: "failed", message: "no planet #1207" });
    expect(held?.at).toMatchObject({ gone: true });

    pages().retry("view", view(PLANET));
    await pagesSettled();
    expect(at("view", view(PLANET))).toEqual({ kind: "fresh" });
    pages().retry("view", view(PLANET));
    expect(mockedIpc.getEntity).toHaveBeenCalledTimes(2);
  });
});

describe("an applied edit", () => {
  it("makes every level and the source of what it touched stale, shown until read again", async () => {
    await readPage("view", view(PLANET));
    await readPage("view", view(PLANET, ["coordinate"]));
    await readPage("view", view(FLEET));
    await readPage("source", PLANET);
    const shown = last("view", view(PLANET));

    touch(PLANET);
    expect(staleAsks("view")).toEqual([view(PLANET), view(PLANET, ["coordinate"])]);
    expect(staleAsks("source")).toEqual([PLANET]);
    expect(last("view", view(PLANET))).toBe(shown);
    expect(freshAnswer(pages().held, "view", view(PLANET))).toBeUndefined();

    await readPage("view", view(PLANET));
    expect(mockedIpc.getEntity).toHaveBeenCalledTimes(4);
  });

  it("throws away a read it overtook rather than holding the bytes as they were", async () => {
    const old = later<ReturnType<typeof entityView>>();
    mockedIpc.getEntity.mockReturnValueOnce(old.promise);
    pages().request("view", view(PLANET));
    touch(PLANET);
    old.land(entityView("planet", { bytes: 1 }));
    await flush();
    expect(last("view", view(PLANET))).toBeUndefined();
    expect(staleAsks("view")).toEqual([view(PLANET)]);

    mockedIpc.getEntity.mockResolvedValueOnce(entityView("planet", { bytes: 2 }));
    await readPage("view", view(PLANET));
    expect(last("view", view(PLANET))?.bytes).toBe(2);
  });

  it("lets a refused read be asked for again once the entity has been edited", async () => {
    mockedIpc.getEntitySource.mockRejectedValueOnce({ kind: "internal", message: "read failed" });
    await readPage("source", PLANET);
    expect(at("source", PLANET)).toMatchObject({ kind: "refused", gone: false });

    touch(PLANET);
    await readPage("source", PLANET);
    expect(at("source", PLANET)).toEqual({ kind: "fresh" });
  });

  it("stales the scripts of the systems it names and leaves the rest", async () => {
    await readPage("scripts", 1);
    pages().noteEdit(editResult({ details_stale: [4, 5] }));
    expect(staleAsks("scripts")).toEqual([]);
    pages().noteEdit(editResult({ details_stale: [1] }));
    expect(staleAsks("scripts")).toEqual([1]);
    expect(last("scripts", 1)).toBe(SYSTEM_SCRIPTS);
  });

  it("forgets what it read of a system whose id now names another", async () => {
    const system = { kind: "system", id: 6 } as const;
    mockedIpc.getClassRolls.mockResolvedValue(classRolls({ body: 60, class: "pc_toxic" }));
    await readPage("view", view(system));
    await readPage("scripts", 7);
    await readPage("scripts", 8);
    await readPage("classRolls", { system: 6, body: 60, className: "pc_toxic" });
    pages().noteEdit(
      editResult({
        delta: {
          systems: [],
          removed: [7],
          renumbered: [
            [6, null],
            [7, 6],
          ],
        },
      }),
    );
    expect([...pages().held.keys()]).toEqual(["scripts/8"]);
  });

  it("stales the page of a planet whose system was renumbered, which names it", async () => {
    mockedIpc.getPlanetPage.mockResolvedValueOnce(planetPage({ id: 70, system: 7 }));
    await readPage("planet", 70);
    const delta = { systems: [], removed: [7], renumbered: [[7, 6]] as [number, number][] };
    pages().noteEdit(editResult({ delta }));
    expect(staleAsks("planet")).toEqual([70]);
  });
});

describe("a save body read alone", () => {
  const ALONE = { id: 40, system: 7 };
  const MOON = 41;

  it.each([
    ["the body", { kind: "planet" as const, id: ALONE.id }],
    ["a moon it hosts", { kind: "planet" as const, id: MOON }],
    [
      "its system, whose star class it resolves through",
      { kind: "system" as const, id: ALONE.system },
    ],
  ])("is kept through an edit to %s, and read again on the next request", async (_, addr) => {
    mockedIpc.getUnlistedBody.mockResolvedValue(
      systemDetails({
        id: ALONE.system,
        planets: [
          planetSummary({ id: ALONE.id }),
          planetSummary({ id: MOON, moon: true, role: "moon", parent: ALONE.id }),
        ],
      }),
    );
    await readPage("unlisted", ALONE);
    await readPage("unlisted", ALONE);
    expect(mockedIpc.getUnlistedBody).toHaveBeenCalledTimes(1);

    touch(addr);
    expect(last("unlisted", ALONE)?.planets).toHaveLength(2);
    expect(staleAsks("unlisted")).toEqual([ALONE]);

    await readPage("unlisted", ALONE);
    expect(mockedIpc.getUnlistedBody).toHaveBeenCalledTimes(2);
    expect(staleAsks("unlisted")).toEqual([]);
  });
});

describe("another document", () => {
  it("forgets everything and drops the answer to a read the closed one asked for", async () => {
    const old = later<ReturnType<typeof entityView>>();
    mockedIpc.getEntity.mockReturnValueOnce(old.promise);
    pages().request("view", view(PLANET));
    pages().clear();
    old.land(entityView("planet"));
    await flush();
    expect(pages().held.size).toBe(0);
  });

  it("is followed: closing one forgets what was read from it", async () => {
    useFileSessionStore.setState({ status: "ready" });
    await readPage("view", view(PLANET));
    useFileSessionStore.setState({ status: "empty" });
    expect(pages().held.size).toBe(0);
  });
});

describe("the species read", () => {
  const COUNTRY = 1;
  const KORINTH = 5;
  const read = async () => {
    await readPage("species", KORINTH);
    await readPage("empireSpecies", COUNTRY);
    await readPage("government", COUNTRY);
  };
  const stale = () => ({
    species: staleAsks("species"),
    empires: staleAsks("empireSpecies"),
    governments: staleAsks("government"),
  });
  const FRESH = { species: [], empires: [], governments: [] };

  beforeEach(async () => {
    mockedIpc.getSpecies.mockImplementation(async (id) => speciesView({ id }));
    mockedIpc.getSpeciesFace.mockResolvedValue({ key: "portrait:human", exact: false });
    mockedIpc.getEmpireSpecies.mockResolvedValue([]);
    mockedIpc.getGovernment.mockResolvedValue(null);
    await read();
  });

  it("come with the face, and without one where it can't be read", async () => {
    expect(last("species", KORINTH)?.face?.key).toBe("portrait:human");
    expect(mockedIpc.getSpeciesFace).toHaveBeenLastCalledWith(speciesView({ id: KORINTH }));
    mockedIpc.getSpeciesFace.mockRejectedValue(new Error("no art"));
    pages().noteGameData();
    expect(stale().species).toEqual([KORINTH]);
    await read();
    expect(last("species", KORINTH)?.face).toBeNull();
    expect(stale()).toEqual(FRESH);
  });

  it("go stale with every government when an edit touches another species", () => {
    touch({ kind: "species", id: 9 });
    expect(stale()).toEqual({ species: [KORINTH], empires: [COUNTRY], governments: [COUNTRY] });
  });

  it("go stale when pops may move, and stay for an edit to anything else", () => {
    touch({ kind: "fleet", id: 9 });
    expect(stale()).toEqual(FRESH);
    touch({ kind: "planet", id: 9 });
    expect(stale()).toEqual({ ...FRESH, species: [KORINTH], empires: [COUNTRY] });
  });
});

describe("other game data", () => {
  it("has everything read through it read again, and leaves what the save alone says", async () => {
    mockedIpc.getUnlistedBody.mockResolvedValue(null);
    mockedIpc.getPlanetPage.mockImplementation(async (id): Promise<PlanetPage> =>
      planetPage({ id }),
    );
    mockedIpc.getStoredResources.mockResolvedValue([]);
    await readPage("unlisted", { id: 77, system: 0 });
    await readPage("planet", 77);
    await readPage("scripts", 1);
    await readPage("stored", 1);
    await readPage("view", view(FLEET));

    pages().noteGameData();
    expect(staleAsks("unlisted")).toEqual([{ id: 77, system: 0 }]);
    expect(staleAsks("planet")).toEqual([77]);
    expect(staleAsks("scripts")).toEqual([1]);
    expect(staleAsks("stored")).toEqual([]);
    expect(staleAsks("view")).toEqual([]);
  });

  it("drops a read still out, which the old game data was answering", async () => {
    const old = later<PlanetPage>();
    mockedIpc.getPlanetPage.mockReturnValueOnce(old.promise);
    pages().request("planet", 78);
    pages().noteGameData();
    old.land(planetPage({ id: 78 }));
    await flush();
    expect(last("planet", 78)).toBeUndefined();

    mockedIpc.getPlanetPage.mockResolvedValueOnce(planetPage({ id: 78, class: "pc_toxic" }));
    await readPage("planet", 78);
    expect(last("planet", 78)?.class).toBe("pc_toxic");
  });

  it("has refused leaders and a refused government asked for again", async () => {
    mockedIpc.getLeaders.mockRejectedValueOnce(REFUSED);
    mockedIpc.getGovernment.mockRejectedValueOnce(REFUSED);
    await readPage("leaders", 1);
    await readPage("government", 1);
    pages().noteGameData();
    expect(staleAsks("leaders")).toEqual([1]);
    expect(staleAsks("government")).toEqual([1]);
  });

  it("leaves an empire's unread leaders to be read, whose leader an edit rewrote", async () => {
    mockedIpc.getLeaders.mockResolvedValue([leaderView()]);
    await readPage("leaders", 1);
    touch({ kind: "leader", id: 11 }, { kind: "country", id: 2 });
    pages().noteGameData();
    expect(staleAsks("leaders").sort()).toEqual([1, 2]);
  });
});
