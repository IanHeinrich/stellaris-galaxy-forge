import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../generated/HeldPrecursor";
import type { Op } from "../generated/Op";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { editor, openFixtureSave } from "./editorFixture";
import { choosePrecursor, planetsKey, useEmpirePrecursorStore } from "./empirePrecursorStore";
import { useGameDataStore } from "./gameDataStore";
import { editResult } from "./fixture";

const COUNTRY = 0;
const TOUCHED = editResult({ touched_entities: [{ kind: "country", id: COUNTRY }] });

const read = (held: HeldPrecursor): EmpirePrecursors => ({
  empires: [{ country: COUNTRY, held }],
  offers: [{ key: "precursor_1" }, { key: "precursor_5" }],
  taken: [],
});

const op = (type: "AddPrecursor" | "RemovePrecursor", precursor: string) =>
  ({ type, country: COUNTRY, precursor }) as unknown as Op;

const store = () => useEmpirePrecursorStore.getState();
const changed = (from: string, to: string) => `Changed from ${from} to ${to}`;

beforeEach(async () => {
  await openFixtureSave();
  mockedIpc.addPrecursorOp.mockImplementation(async (_, p) => op("AddPrecursor", p));
  mockedIpc.removePrecursorOp.mockImplementation(async (_, p) => op("RemovePrecursor", p));
  mockedIpc.applyOp.mockResolvedValue(TOUCHED);
  mockedIpc.undo.mockResolvedValue(TOUCHED);
});

describe("an empire's precursor", () => {
  it("is read once, and again after an edit, undo included, touches an empire", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read({ kind: "none" }));
    store().request();
    store().request();
    await until(() => expect(store().read).toEqual(read({ kind: "none" })));
    expect(mockedIpc.getEmpirePrecursors).toHaveBeenCalledTimes(1);

    await choosePrecursor(COUNTRY, { kind: "none" }, "precursor_1", changed);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op("AddPrecursor", "precursor_1"));
    expect(store().stale).toBe(true);
    const given = read({ kind: "given", precursor: "precursor_1" });
    mockedIpc.getEmpirePrecursors.mockResolvedValue(given);
    store().request();
    await until(() => expect(store().read).toEqual(given));

    await choosePrecursor(COUNTRY, given.empires[0].held, null, changed);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op("RemovePrecursor", "precursor_1"));

    await editor().undo();
    expect(mockedIpc.undo).toHaveBeenCalled();
    expect(store().stale).toBe(true);
    store().request();
    await until(() => expect(store().stale).toBe(false));
    expect(mockedIpc.getEmpirePrecursors).toHaveBeenCalledTimes(3);
  });

  it("changes one given precursor for another in one edit", async () => {
    const held: HeldPrecursor = { kind: "given", precursor: "precursor_1" };
    await choosePrecursor(COUNTRY, held, "precursor_5", changed);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: "Changed from precursor_1 to precursor_5",
      ops: [op("RemovePrecursor", "precursor_1"), op("AddPrecursor", "precursor_5")],
    });
  });

  it("gives a precursor that needs a planet on the planet chosen, in a change too", async () => {
    await choosePrecursor(COUNTRY, { kind: "none" }, "precursor_zroni_1", changed, 42);
    expect(mockedIpc.addPrecursorOp).toHaveBeenLastCalledWith(COUNTRY, "precursor_zroni_1", 42);
    const held: HeldPrecursor = { kind: "given", precursor: "precursor_1" };
    await choosePrecursor(COUNTRY, held, "precursor_baol_1", changed, 43);
    expect(mockedIpc.addPrecursorOp).toHaveBeenLastCalledWith(COUNTRY, "precursor_baol_1", 43);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(
      expect.objectContaining({
        type: "Batch",
        ops: [op("RemovePrecursor", "precursor_1"), op("AddPrecursor", "precursor_baol_1")],
      }),
    );
  });

  it("reads a precursor's planets once, and again after any edit", async () => {
    const planets = [{ body: 7, system: 1, name: "Kel", class: "pc_barren", class_name: "Barren" }];
    const landed = { kind: "read", planets };
    mockedIpc.getPrecursorPlanets.mockResolvedValue(planets);
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    const key = planetsKey(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)).toEqual(landed));
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledTimes(1);
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledWith(COUNTRY, "precursor_zroni_1");

    mockedIpc.applyOp.mockResolvedValue(editResult());
    await editor().applyOp({ type: "RenameSystem", system: 0, name: "Kel" } as Op);
    expect(store().planets.has(key)).toBe(false);
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.get(key)).toEqual(landed));
    expect(mockedIpc.getPrecursorPlanets).toHaveBeenCalledTimes(2);
  });

  it("reads the empires and planets again once game data reloads", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read({ kind: "none" }));
    mockedIpc.getPrecursorPlanets.mockResolvedValue([]);
    store().request();
    store().requestPlanets(COUNTRY, "precursor_zroni_1");
    const key = planetsKey(COUNTRY, "precursor_zroni_1");
    await until(() => expect(store().planets.has(key)).toBe(true));
    await until(() => expect(store().read).not.toBeNull());

    useGameDataStore.setState({ version: useGameDataStore.getState().version + 1 });
    expect(store().stale).toBe(true);
    expect(store().planets.has(key)).toBe(false);
    const reloaded = { ...read({ kind: "none" }), offers: [{ key: "precursor_zroni_1" }] };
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
    await until(() => expect(store().planets.get(key)).toEqual({ kind: "read", planets: [] }));
  });

  it("shows a change as sent until the empires are read again, or until it fails", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read({ kind: "none" }));
    store().request();
    await until(() => expect(store().read).not.toBeNull());
    await choosePrecursor(COUNTRY, { kind: "none" }, "precursor_1", changed);
    expect(store().giving).toEqual({ country: COUNTRY, precursor: "precursor_1" });
    mockedIpc.getEmpirePrecursors.mockResolvedValue(
      read({ kind: "given", precursor: "precursor_1" }),
    );
    store().request();
    await until(() => expect(store().giving).toBeNull());

    mockedIpc.applyOp.mockRejectedValue(new Error("refused"));
    await choosePrecursor(COUNTRY, { kind: "none" }, "precursor_5", changed);
    expect(store().giving).toBeNull();
  });

  it("sends nothing for the precursor it holds, or for one that came another way", async () => {
    const given: HeldPrecursor = { kind: "given", precursor: "precursor_1" };
    expect(await choosePrecursor(COUNTRY, given, "precursor_1", changed)).toBe(false);
    const other: HeldPrecursor = { kind: "other", precursor: "precursor_1" };
    expect(await choosePrecursor(COUNTRY, other, "precursor_5", changed)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("leaves the read alone after an edit that touches no empire", async () => {
    mockedIpc.getEmpirePrecursors.mockResolvedValue(read({ kind: "none" }));
    store().request();
    await until(() => expect(store().read).not.toBeNull());
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await editor().applyOp({ type: "RenameSystem", system: 0, name: "Kel" } as Op);
    expect(store().stale).toBe(false);
  });

  it("opens the empire's page, its chosen precursor waiting", () => {
    store().openBlock(COUNTRY, "Test Empire", "precursor_5", 3);
    expect(store().focus).toMatchObject({ country: COUNTRY, chosen: "precursor_5", system: 3 });
    store().pickPlanet(9);
    expect(store().focus).toMatchObject({ chosen: "precursor_5", body: 9 });
    store().wait(COUNTRY, "precursor_zroni_1");
    expect(store().focus).toMatchObject({ chosen: "precursor_zroni_1", system: null, body: null });
    store().settle();
    expect(store().focus).toBeNull();
  });
});
