import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { EmpirePrecursors } from "../generated/EmpirePrecursors";
import type { HeldPrecursor } from "../generated/HeldPrecursor";
import type { Op } from "../generated/Op";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { editor, openFixtureSave } from "./editorFixture";
import { choosePrecursor, useEmpirePrecursorStore } from "./empirePrecursorStore";
import { editResult } from "./fixture";

const COUNTRY = 0;
const TOUCHED = editResult({ touched_entities: [{ kind: "country", id: COUNTRY }] });

const read = (held: HeldPrecursor): EmpirePrecursors => ({
  empires: [{ country: COUNTRY, held }],
  offers: [{ key: "precursor_1" }, { key: "precursor_5" }],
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
    store().openBlock(COUNTRY, "Test Empire", "precursor_5");
    expect(store().focus).toMatchObject({ country: COUNTRY, chosen: "precursor_5" });
    store().settle();
    expect(store().focus).toBeNull();
  });
});
