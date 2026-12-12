import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { flagPickRows } from "../lib/flagPicker";
import { mockedIpc } from "../test/ipc";
import { openFixtureSave } from "./editorFixture";
import { editResult } from "./fixture";
import {
  nameProbes,
  nameRefusal,
  useFlagPickerStore,
  type FlagChoiceTarget,
  type FlagTarget,
} from "./flagPickerStore";
import { useGameDataStore } from "./gameDataStore";

const picker = () => useFlagPickerStore.getState();

const holder = { kind: "system", system: 3 } as const;
const PAGE: FlagTarget = {
  key: "system:3",
  holders: [{ holder, names: [] }],
  level: "system",
  system: 3,
  sends: null,
};
const chosen: string[] = [];
const BRUSH: FlagChoiceTarget = {
  key: "flag-brush",
  level: "system",
  choose: (name) => chosen.push(name),
};

/** The row the search `name` offers to type in. */
function typed(name: string) {
  const [row] = flagPickRows("system", [], {
    held: new Set(),
    query: name,
    chip: "All",
    regions: new Map(),
    groups: new Map(),
    freeRefusal: null,
  });
  return row;
}

beforeEach(async () => {
  vi.clearAllMocks();
  await openFixtureSave();
  picker().reset();
  chosen.length = 0;
  useGameDataStore.setState({ status: "ready" });
  mockedIpc.applyOp.mockResolvedValue(editResult());
  mockedIpc.getFlagGroups.mockResolvedValue([]);
  mockedIpc.getFlagsIn.mockResolvedValue([]);
  mockedIpc.searchFlags.mockResolvedValue([]);
});

describe("the flag picker choosing for the Flag brush", () => {
  it("hands the picked name over and closes, sending nothing", async () => {
    picker().open(BRUSH);
    await picker().add(typed("sgf_probe"));
    expect(chosen).toEqual(["sgf_probe"]);
    expect(picker().target).toBeNull();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("takes the place of a page's picker and gives it back clean, either way round", async () => {
    picker().open(PAGE);
    picker().setQuery("guard");
    await picker().add(typed("sgf_probe"));
    expect(picker().added).toBe("Added sgf_probe");

    picker().open(BRUSH);
    expect(picker().target?.key).toBe("flag-brush");
    expect([picker().query, picker().added]).toEqual(["", null]);

    picker().open(PAGE);
    expect([picker().query, picker().added]).toEqual(["", null]);
    await picker().add(typed("sgf_other"));
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddFlag",
      holder,
      name: "sgf_other",
    });
    expect(chosen).toEqual([]);

    picker().open(BRUSH);
    picker().setQuery("pre");
    picker().open(PAGE);
    picker().open(BRUSH);
    expect(picker().query).toBe("");
    await picker().add(typed("precursor_1"));
    expect(chosen).toEqual(["precursor_1"]);
  });

  it("checks a typed name against the core's rule on the galaxy, whichever way it holds it", () => {
    const galaxy = { kind: "galaxy" };
    expect(nameProbes(BRUSH, "sgf_probe")).toEqual({
      add: { type: "AddFlag", holder: galaxy, name: "sgf_probe" },
      remove: { type: "RemoveFlag", holder: galaxy, name: "sgf_probe" },
    });
    expect(nameRefusal(BRUSH, "Unchanged", null)).toBeNull();
    expect(nameRefusal(BRUSH, null, "Not held")).toBeNull();
    expect(nameRefusal(BRUSH, "Bad name", "Bad name")).toBe("Bad name");
    expect(nameRefusal(BRUSH, "Bad name", undefined)).toBeUndefined();
    expect(nameProbes(PAGE, "sgf_probe")).toEqual({
      add: { type: "AddFlag", holder, name: "sgf_probe" },
      remove: null,
    });
    expect(nameRefusal(PAGE, "Unchanged", undefined)).toBe("Unchanged");
  });
});
