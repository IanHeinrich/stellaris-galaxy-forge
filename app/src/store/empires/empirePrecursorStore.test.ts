import { beforeEach, describe, expect, it } from "vitest";

import type { EmpirePrecursors } from "../../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../../generated/HeldPrecursor";
import type { Op } from "../../generated/Op";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { applyOp } from "../editor/editorEdits";
import { editor, openFixtureSave } from "../editorFixture";
import {
  givePrecursor,
  planetsKey,
  removePrecursor,
  useEmpirePrecursorStore,
} from "./empirePrecursorStore";
import { useInspectorStore } from "../inspectorStore";
import { useGameDataStore } from "../gameDataStore";
import { editResult } from "../fixture";
import { ready } from "../../lib/read";

const COUNTRY = 0;
const TOUCHED = editResult({ touched_entities: [{ kind: "country", id: COUNTRY }] });

const read = (...held: HeldPrecursor[]): EmpirePrecursors => ({
  empires: [{ country: COUNTRY, held }],
  offers: [{ key: "precursor_1" }, { key: "precursor_5" }],
  taken: [],
});

const op = (type: "AddPrecursor" | "RemovePrecursor", precursor: string) =>
  ({ type, country: COUNTRY, precursor }) as unknown as Op;

const store = () => useEmpirePrecursorStore.getState();
const given = (precursor: string): HeldPrecursor => ({ kind: "given", precursor });

beforeEach(async () => {
  await openFixtureSave();
  mockedIpc.addPrecursorOp.mockImplementation(async (_, p) => op("AddPrecursor", p));
  mockedIpc.removePrecursorOp.mockImplementation(async (_, p) => op("RemovePrecursor", p));
  mockedIpc.applyOp.mockResolvedValue(TOUCHED);
  mockedIpc.undo.mockResolvedValue(TOUCHED);
});

describe("an empire's precursors", () => {
  it("are read once, and again after an edit, undo included, touches an empire", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read());
    store().request();
    store().request();
    await until(() => expect(store().read).toEqual(read()));
    expect(mockedIpc.getEmpirePrecursors).toHaveBeenCalledTimes(1);

    await givePrecursor(COUNTRY, "precursor_1");
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op("AddPrecursor", "precursor_1"));
    expect(store().stale).toBe(true);
    const vultaum = read(given("precursor_1"));
    mockedIpc.getEmpirePrecursors.mockResolvedValue(vultaum);
    store().request();
    await until(() => expect(store().read).toEqual(vultaum));

    await removePrecursor(COUNTRY, "precursor_1");
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op("RemovePrecursor", "precursor_1"));

    await editor().undo();
    expect(mockedIpc.undo).toHaveBeenCalled();
    expect(store().stale).toBe(true);
    store().request();
    await until(() => expect(store().stale).toBe(false));
    expect(mockedIpc.getEmpirePrecursors).toHaveBeenCalledTimes(3);
  });

  it("gives a precursor that needs a planet on the planet chosen, alone", async () => {
    await givePrecursor(COUNTRY, "precursor_zroni_1", 42);
    expect(mockedIpc.addPrecursorOp).toHaveBeenLastCalledWith(COUNTRY, "precursor_zroni_1", 42);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op("AddPrecursor", "precursor_zroni_1"));
  });

  it("reads a precursor's planets once, and again after any edit", async () => {
    const planets = [{ body: 7, system: 1, name: "Kel", class: "pc_barren", class_name: "Barren" }];
    const landed = ready(planets);
    mockedIpc.getPrecursorPlanets.mockResolvedValue(planets);
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    const key = planetsKey(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)).toEqual(landed));
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledWith(COUNTRY, "precursor_zroni_1");

    mockedIpc.applyOp.mockResolvedValue(editResult());
    await applyOp({ type: "RenameSystem", system: 0, name: "Kel" } as Op);
    expect(store().planets.has(key)).toBe(false);
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)).toEqual(landed));
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledTimes(2);
  });

  it("reads the empires and planets again once game data reloads", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read());
    mockedIpc.getPrecursorPlanets.mockResolvedValue([]);
    store().request();
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    const key = planetsKey(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.has(key)).toBe(true));
    await until(() => expect(store().read).not.toBeNull());

    useGameDataStore.setState({ version: useGameDataStore.getState().version + 1 });
    expect(store().stale).toBe(true);
    expect(store().planets.has(key)).toBe(false);
    const reloaded = { ...read(), offers: [{ key: "precursor_zroni_1" }] };
    mockedIpc.getEmpirePrecursors.mockResolvedValue(reloaded);
    store().request();
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().read).toEqual(reloaded));
    await until(() => expect(store().planets.has(key)).toBe(true));
    expect(mockedIpc.getEmpirePrecursors).toHaveBeenCalledTimes(2);
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledTimes(2);
  });

  it("says what failed when the planets can't be read, and reads them again on retry", async () => {
    mockedIpc.getPrecursorPlanets.mockRejectedValue(new Error("no game data"));
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    const key = planetsKey(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)?.kind).toBe("failed"));
    mockedIpc.getPrecursorPlanets.mockResolvedValue([]);
    store().retryPlanets(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)).toEqual(ready([])));
  });

  it("shows a change as sent until the empires are read again, or until it fails", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read(given("precursor_1")));
    store().request();
    await until(() => expect(store().read).not.toBeNull());
    await givePrecursor(COUNTRY, "precursor_5");
    expect(store().giving).toEqual({ country: COUNTRY, precursor: "precursor_5", change: "add" });
    mockedIpc.getEmpirePrecursors.mockResolvedValue(
      read(given("precursor_1"), given("precursor_5")),
    );
    store().request();
    await until(() => expect(store().giving).toBeNull());

    await removePrecursor(COUNTRY, "precursor_1");
    expect(store().giving).toEqual({
      country: COUNTRY,
      precursor: "precursor_1",
      change: "remove",
    });
    mockedIpc.applyOp.mockRejectedValue(new Error("refused"));
    await givePrecursor(COUNTRY, "precursor_5");
    expect(store().giving).toBeNull();
  });

  it("leaves the read alone after an edit that touches no empire", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read());
    store().request();
    await until(() => expect(store().read).not.toBeNull());
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await applyOp({ type: "RenameSystem", system: 0, name: "Kel" } as Op);
    expect(store().stale).toBe(false);
  });

  it("opens the empire's precursors over its page, its chosen precursor waiting", () => {
    store().openBlock(COUNTRY, "Test Empire", "precursor_5", 3);
    expect(store().focus).toMatchObject({
      country: COUNTRY,
      chosen: "precursor_5",
      system: 3,
    });
    expect(useInspectorStore.getState().stack.map(({ ref }) => ref)).toEqual([
      { kind: "galaxy" },
      { kind: "country", id: COUNTRY },
      { kind: "country_part", country: COUNTRY, part: "precursors" },
    ]);
    store().pickPlanet(9);
    expect(store().focus).toMatchObject({ chosen: "precursor_5", body: 9 });
    store().wait(COUNTRY, "precursor_zroni_1");
    expect(store().focus).toMatchObject({ chosen: "precursor_zroni_1", system: null, body: null });
    store().settle();
    expect(store().focus).toBeNull();
  });
});
