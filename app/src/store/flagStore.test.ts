import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import type { Flag } from "../generated/Flag";
import type { FlagHolder } from "../generated/FlagHolder";
import { flagPickRows } from "../lib/flagPicker";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { openFixtureSave } from "./editorFixture";
import { useDetailsStore } from "./detailsStore";
import { editResult, systemDetails } from "./fixture";
import { useFlagPickerStore } from "./flagPickerStore";
import { addFlag, removeFlag, setPrecursorRegion } from "./flagStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";

const HOLDERS: FlagHolder[] = [
  { kind: "galaxy" },
  { kind: "system", system: 3 },
  { kind: "body", body: 12 },
  { kind: "country", country: 0 },
];

const picker = () => useFlagPickerStore.getState();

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
    await setPrecursorRegion(3, "precursor_1", true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder,
      name: "precursor_1",
    });
    await setPrecursorRegion(3, "precursor_1", false);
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

describe("the Add flag picker", () => {
  const target = {
    key: "country:0",
    holder: { kind: "country", country: 0 } as const,
    level: "country" as const,
    held: [],
    system: null,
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
      groups: new Map(),
      freeRefusal: null,
    }).find((each) => !each.free)!;
    await picker().add(first);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder: target.holder,
      name: "first_contact_event",
    });
    expect(picker().added).toBe("Added first_contact_event");
    expect(picker().target?.key).toBe("country:0");
    expect(picker().query).toBe("first");
  });

  it("narrows a group's rows to the search", async () => {
    mockedIpc.getFlagGroups.mockResolvedValue([]);
    mockedIpc.searchFlags.mockResolvedValue([row("a_one")]);
    mockedIpc.getFlagsIn.mockResolvedValue([row("a_one"), row("a_two")]);
    picker().open(target);
    picker().setChip("set_by_event");
    picker().setQuery("one");
    await until(() => expect(picker().choices?.list.map((r) => r.name)).toEqual(["a_one"]));
    expect(mockedIpc.getFlagsIn).toHaveBeenLastCalledWith("country", { kind: "set_by_event" });
    expect(picker().choices?.list.map((r) => r.name)).toEqual(["a_one"]);
  });
});
