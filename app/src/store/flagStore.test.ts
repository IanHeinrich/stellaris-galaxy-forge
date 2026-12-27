import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Flag } from "../generated/Flag";
import type { FlagHolder } from "../generated/FlagHolder";
import { flagPickRows } from "../lib/flagPicker";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { openFixtureSave } from "./editorFixture";
import { useDetailsStore } from "./detailsStore";
import { editResult, systemDetails } from "./fixture";
import { useFlagPickerStore } from "./pickers/flagPickerStore";
import { dayOneFlags, systemNode } from "../test/builders";
import { useEditorStore } from "./editorStore";
import {
  addFlag,
  removeFlag,
  selectSystemsWithFlag,
  setFlagOn,
  setPrecursorRegion,
} from "./flagStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { described } from "../test/builders";
import { valueOf } from "../lib/read";

const HOLDERS: FlagHolder[] = [
  { kind: "galaxy" },
  { kind: "system", system: 3 },
  { kind: "body", body: 12 },
  { kind: "country", country: 0 },
];

const picker = () => useFlagPickerStore.getState();

const VULTAUM = { key: "precursor_1", name: "Vultaum" };

beforeEach(async () => {
  vi.clearAllMocks();
  await openFixtureSave();
  picker().reset();
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

describe("a flag edit", () => {
  it.each(HOLDERS)("adds and removes a flag on the $kind", async (holder) => {
    await addFlag(holder, "sgf_probe");
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder,
      name: "sgf_probe",
    });
    await removeFlag(holder, "sgf_probe");
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "RemoveFlag",
      holder,
      name: "sgf_probe",
    });
  });

  it("puts a system in a precursor's region and takes it out with the precursor's flag", async () => {
    const holder = { kind: "system", system: 3 };
    await setPrecursorRegion([systemNode({ id: 3 })], VULTAUM, true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder,
      name: "precursor_1",
    });
    await setPrecursorRegion(
      [systemNode({ id: 3, flags: dayOneFlags("precursor_1") })],
      VULTAUM,
      false,
    );
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "RemoveFlag",
      holder,
      name: "precursor_1",
    });
  });

  it("stales the details of a body's system, which its page reads its flags from", async () => {
    const SYS = 1;
    useDetailsStore.setState({ details: new Map([[SYS, systemDetails({ id: SYS })]]) });
    mockedIpc.applyOp.mockResolvedValue(editResult({ details_stale: [SYS], keeps_bodies: true }));
    await addFlag({ kind: "body", body: 12 }, "sgf_probe");
    expect(useDetailsStore.getState().stale.has(SYS)).toBe(true);
  });

  it("keeps the global flags' values as the edit sends them back", async () => {
    const flags: Flag[] = [
      { name: "game_started", value: { kind: "plain", date: 62808000 } },
      { name: "sgf_probe", value: { kind: "timed", date: 62808000, days: 30 } },
    ];
    mockedIpc.applyOp.mockResolvedValue(
      editResult({ delta: { systems: [], global_flags: flags } }),
    );
    await addFlag({ kind: "galaxy" }, "sgf_probe");
    expect(useGalaxyStore.getState().globalFlags).toEqual(flags);
  });
});

describe("a flag edit over a selection", () => {
  const SYSTEMS = [
    systemNode({ id: 1, flags: dayOneFlags("guardian", "precursor_1") }),
    systemNode({ id: 2, flags: dayOneFlags("precursor_1") }),
    systemNode({ id: 3, flags: dayOneFlags("guardian") }),
  ];
  const held = SYSTEMS.map((s) => ({
    holder: { kind: "system" as const, system: s.id },
    names: s.flags.map((f) => f.name),
  }));
  const system = (id: number) => ({ kind: "system", system: id });

  it("adds a flag to the systems that lack it as one edit", async () => {
    expect(await setFlagOn(held, "guardian", true)).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder: system(2),
      name: "guardian",
    });

    mockedIpc.applyOp.mockClear();
    await setFlagOn(held, "sgf_probe", true);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: described("Added flag sgf_probe to 3 systems"),
      ops: [1, 2, 3].map((id) => ({ type: "AddFlag", holder: system(id), name: "sgf_probe" })),
    });
  });

  it("sends one edit while another is out, and says what each applied edit did", async () => {
    const notes: string[] = [];
    const sends = { lock: { sending: false }, where: null, report: (n: string) => notes.push(n) };
    const first = setFlagOn(held, "sgf_probe", true, sends);
    expect(await setFlagOn(held, "sgf_probe", true, sends)).toBe(false);
    expect(await first).toBe(true);
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
    expect(notes).toEqual(["Added flag sgf_probe to 3 systems."]);
    expect(sends.lock.sending).toBe(false);
  });

  it("removes a flag from the systems that have it, and sends nothing where none has it", async () => {
    const sends = { lock: { sending: false }, where: "the selection", report: () => undefined };
    await setFlagOn(held, "guardian", false, sends);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: described("Removed flag guardian from 2 systems in the selection"),
      ops: [1, 3].map((id) => ({ type: "RemoveFlag", holder: system(id), name: "guardian" })),
    });
    mockedIpc.applyOp.mockClear();
    expect(await setFlagOn(held, "sgf_probe", false)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("puts every system of a partly ticked region in it, then takes it off all of them", async () => {
    const notes: string[] = [];
    const sends = { lock: { sending: false }, where: null, report: (n: string) => notes.push(n) };
    await setPrecursorRegion(SYSTEMS, VULTAUM, true, sends);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder: system(3),
      name: "precursor_1",
    });
    const all = SYSTEMS.map((s) => ({ ...s, flags: dayOneFlags("precursor_1") }));
    await setPrecursorRegion(all, VULTAUM, false, sends);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: described("Removed flag precursor_1 from 3 systems"),
      ops: [1, 2, 3].map((id) => ({ type: "RemoveFlag", holder: system(id), name: "precursor_1" })),
    });
    expect(notes).toEqual(["Added Vultaum to 1 system.", "Removed Vultaum from 3 systems."]);
  });

  it("counts a flag an edit added, as the edit sends the system back", async () => {
    useGalaxyStore.setState({ systems: new Map(SYSTEMS.map((s) => [s.id, s])) });
    const added = { ...SYSTEMS[1], flags: dayOneFlags("precursor_1", "guardian") };
    mockedIpc.applyOp.mockResolvedValueOnce(editResult({ delta: { systems: [added] } }));
    await setFlagOn(held, "guardian", true);
    expect(
      useGalaxyStore
        .getState()
        .systems.get(2)
        ?.flags.map((f) => f.name),
    ).toContain("guardian");
    await selectSystemsWithFlag("guardian");
    expect(useEditorStore.getState().selection).toEqual([1, 2, 3]);
  });

  it("selects every system in the galaxy with a flag, in place of the selection", async () => {
    useGalaxyStore.setState({ systems: new Map(SYSTEMS.map((s) => [s.id, s])) });
    await useEditorStore.getState().setSelection([2], "replace");
    await selectSystemsWithFlag("guardian");
    expect(useEditorStore.getState().selection).toEqual([1, 3]);
  });
});

describe("the Add flag picker", () => {
  const holder = { kind: "country", country: 0 } as const;
  const target = {
    key: "country:0",
    holders: [{ holder, names: [] }],
    name: null,
    level: "country" as const,
    system: null,
    sends: null,
  };
  const row = (name: string) => ({
    level: "country" as const,
    name,
    label: name,
    set: true,
    template: null,
    sources: ["vanilla"],
  });

  it("reads the level's groups and the search from the catalogue, adds with AddFlag and stays open", async () => {
    mockedIpc.getFlagGroups.mockResolvedValue([{ group: { kind: "set_by_event" }, count: 1 }]);
    mockedIpc.getFlagsIn.mockResolvedValue([]);
    mockedIpc.searchFlags.mockResolvedValue([row("first_contact_event")]);
    picker().open(target);
    await until(() => expect(picker().choices !== null && picker().groups !== null).toBe(true));
    expect(mockedIpc.searchFlags).toHaveBeenLastCalledWith("country", "");
    expect(mockedIpc.getFlagGroups).toHaveBeenCalledWith("country");

    picker().setQuery("first");
    await until(() => expect(mockedIpc.searchFlags).toHaveBeenCalledTimes(2));
    expect(mockedIpc.searchFlags).toHaveBeenLastCalledWith("country", "first");

    const first = flagPickRows("country", [row("first_contact_event")], {
      held: new Set(),
      query: "first",
      chip: "All",
      regions: new Map(),
      systems: null,
      groups: new Map(),
      freeRefusal: null,
    }).find((each) => !each.free)!;
    await picker().add(first);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder,
      name: "first_contact_event",
    });
    expect(picker().added).toBe("Added first_contact_event");
    expect(picker().target?.key).toBe("country:0");
    expect(picker().query).toBe("first");
  });

  it("adds to each of several holders that lacks the flag, as one edit, and says how many", async () => {
    mockedIpc.getFlagGroups.mockResolvedValue([]);
    mockedIpc.searchFlags.mockResolvedValue([]);
    const bodies = {
      key: "bodies:body:12,body:13,body:14",
      holders: [12, 13, 14].map((body) => ({
        holder: { kind: "body" as const, body },
        names: body === 13 ? ["sgf_probe"] : [],
      })),
      name: null,
      level: "planet" as const,
      system: 1,
      sends: { lock: { sending: false }, where: "Sol", report: () => undefined },
    };
    picker().open(bodies);
    const [free] = flagPickRows("planet", [], {
      held: new Set(),
      query: "sgf_probe",
      chip: "All",
      regions: new Map(),
      systems: null,
      groups: new Map(),
      freeRefusal: null,
    });
    await picker().add(free);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "Batch",
      description: described("Added flag sgf_probe to 2 planets in Sol"),
      ops: [12, 14].map((body) => ({
        type: "AddFlag",
        holder: { kind: "body", body },
        name: "sgf_probe",
      })),
    });
    expect(picker().added).toBe("Added sgf_probe to 2 planets");
  });

  it("narrows a group's rows to the search", async () => {
    mockedIpc.getFlagGroups.mockResolvedValue([]);
    mockedIpc.searchFlags.mockResolvedValue([row("a_one")]);
    mockedIpc.getFlagsIn.mockResolvedValue([row("a_one"), row("a_two")]);
    picker().open(target);
    picker().setChip("set_by_event");
    picker().setQuery("one");
    await until(() => expect(valueOf(picker().choices)?.map((r) => r.name)).toEqual(["a_one"]));
    expect(mockedIpc.getFlagsIn).toHaveBeenLastCalledWith("country", { kind: "set_by_event" });
    expect(valueOf(picker().choices)?.map((r) => r.name)).toEqual(["a_one"]);
  });
});
