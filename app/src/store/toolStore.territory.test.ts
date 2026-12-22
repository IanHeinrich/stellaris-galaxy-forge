import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { confirm } from "@tauri-apps/plugin-dialog";
import type { SystemDetails } from "../generated/SystemDetails";
import type { SystemNode } from "../generated/SystemNode";
import { SAVE_CAPABILITIES } from "../lib/capabilities";
import { detail, planetSummary, systemDetails } from "../test/builders";
import { flush } from "../test/flush";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { run } from "./commands";
import { openFixtureSave, openFixtureScenario, sessionError } from "./editorFixture";
import { useDetailsStore } from "./detailsStore";
import { countryNode, editResult, name, OPEN_RESULT, SYSTEMS } from "./fixture";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { giveMarkedSystems } from "./systemHandover";
import { useToolStore } from "./toolStore";

const UNE = 1;
const BLORG = 2;
/** Who has each fixture system: 0 and 1 the UNE, 2 to 4 the Blorg, 5 no one. */
const OWNERS = [UNE, UNE, BLORG, BLORG, BLORG, null];
/** The systems with one colony of their owner. */
const COLONISED = [0, 2, 3];

const tools = () => useToolStore.getState();
const marked = () => Object.fromEntries(tools().marks);
const effects = { focusSearch: vi.fn(), browseInitializers: vi.fn() };
const esc = () => run("clearSelection", false, effects);

const owned = (s: SystemNode): SystemNode => ({
  ...s,
  name: { ...name(`S${s.id}`), literal: true },
  owner: OWNERS[s.id],
});

function detailsOf(id: number): SystemDetails {
  const owner = OWNERS[id];
  const planets = COLONISED.includes(id) ? [planetSummary({ colonised: true, owner })] : [];
  return systemDetails({ id, planets });
}

const empire = (id: number, called: string, colony_count: number, system_count: number) =>
  countryNode({ id, name: name(called), name_key: called, colony_count, system_count });

/** The fixture save held by two empires, the Territory tool picked for the UNE, colonies read. */
async function territory(): Promise<void> {
  await openFixtureSave();
  mockedIpc.getSystemDetails.mockImplementation(async (ids) => ids.map(detailsOf));
  mockedIpc.applyOp.mockResolvedValue(editResult());
  useGalaxyStore.setState({
    systems: new Map(SYSTEMS.map((s) => [s.id, owned(s)])),
    countries: new Map([
      [UNE, empire(UNE, "United Nations of Earth", 1, 2)],
      [BLORG, empire(BLORG, "Blorg Commonality", 2, 3)],
    ]),
  });
  tools().setTool("territory");
  tools().setTerritoryTo(UNE);
  await until(() => expect(useDetailsStore.getState().details.has(4)).toBe(true));
}

/** Applies an edit that gives `system` to `owner`, as undo, redo or the Owner field would. */
function reowned(system: number, owner: number | null): void {
  const node = useGalaxyStore.getState().systems.get(system)!;
  useGalaxyStore.getState().applyDelta({ systems: [{ ...node, owner }] });
}

beforeEach(territory);

describe("picking the Territory tool", () => {
  it("is offered where a system's owner can be changed and nowhere else", async () => {
    tools().setTool("select");
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, set_system_owner: false },
    });
    expect(tools().setTool("territory")).toBe(false);
    await openFixtureScenario();
    expect(tools().setTool("territory")).toBe(false);
  });

  it("starts with the first empire the Owner field lists, and keeps the one picked", () => {
    useToolStore.setState({ tool: "select", territoryTo: null });
    tools().setTool("territory");
    expect(tools().territoryTo).toBe(BLORG);
    tools().setTerritoryTo("unowned");
    tools().setTool("select");
    tools().setTool("territory");
    expect(tools().territoryTo).toBe("unowned");
  });
});

describe("marking", () => {
  it("marks a clicked system, takes the mark off on the next click, and re-marks for another", () => {
    tools().markSystem(2);
    expect(marked()).toEqual({ 2: UNE });
    tools().markSystem(2);
    expect(marked()).toEqual({});
    tools().markSystem(4);
    tools().setTerritoryTo("unowned");
    tools().markSystem(4);
    expect(marked()).toEqual({ 4: "unowned" });
  });

  it("says why a clicked system can't be marked, until the next one is", () => {
    tools().markSystem(1);
    expect(sessionError()).toBe("S1 is already United Nations of Earth's.");
    tools().setTerritoryTo("unowned");
    tools().markSystem(2);
    expect(sessionError()).toBe("S2 has a colony, so it can't be made unowned.");
    tools().markSystem(5);
    expect(sessionError()).toBe("S5 is already unowned.");
    expect(marked()).toEqual({});
    tools().markSystem(4);
    expect(sessionError()).toBeNull();
    expect(marked()).toEqual({ 4: "unowned" });
  });

  it("carries a stroke on as it began, skipping what can't be marked without a word", () => {
    tools().sweepMarks([1, 2]);
    tools().sweepMarks([2, 3]);
    tools().endMarkStroke(false);
    expect(marked()).toEqual({ 2: UNE, 3: UNE });
    expect(sessionError()).toBeNull();
    tools().sweepMarks([3]);
    tools().sweepMarks([4, 2]);
    tools().endMarkStroke(false);
    expect(marked()).toEqual({});
  });

  it("puts back the marks from before a stroke that is cancelled", () => {
    tools().markSystem(2);
    tools().sweepMarks([3, 4]);
    tools().endMarkStroke(true);
    expect(marked()).toEqual({ 2: UNE });
  });

  it("drops a mark made before its colony was read, and says so", async () => {
    tools().setTerritoryTo("unowned");
    useDetailsStore.getState().clear();
    tools().markSystem(2);
    expect(marked()).toEqual({ 2: "unowned" });
    await until(() => expect(marked()).toEqual({}));
    expect(sessionError()).toBe("S2 has a colony, so it can't be made unowned.");
  });
});

describe("the marks", () => {
  it("clear on Esc, and the next Esc leaves the tool", () => {
    tools().markSystem(2);
    esc();
    expect(marked()).toEqual({});
    expect(tools().tool).toBe("territory");
    esc();
    expect(tools().tool).toBe("select");
  });

  it("go with the tool and with the document", async () => {
    tools().markSystem(2);
    tools().setTool("select");
    expect(marked()).toEqual({});
    tools().setTool("territory");
    tools().markSystem(2);
    await useFileSessionStore.getState().openSave(OPEN_RESULT.path);
    expect(marked()).toEqual({});
    expect(tools().territoryTo).toBeNull();
  });

  it("are dropped when an edit settles one, follow a renumbering and lose a removed system", () => {
    for (const id of [2, 3, 4]) tools().markSystem(id);
    reowned(2, UNE);
    expect(marked()).toEqual({ 3: UNE, 4: UNE });
    const four = useGalaxyStore.getState().systems.get(4)!;
    useGalaxyStore.getState().applyDelta({
      systems: [{ ...four, id: 3 }],
      removed: [4],
      renumbered: [
        [3, null],
        [4, 3],
      ],
    });
    expect(marked()).toEqual({ 3: UNE });
  });
});

it("drops the marks for an empire a reload leaves out, and picks another", () => {
  tools().markSystem(2);
  const countries = new Map(useGalaxyStore.getState().countries);
  countries.delete(UNE);
  useGalaxyStore.setState({ countries });
  expect(marked()).toEqual({});
  expect(tools().territoryTo).toBe(BLORG);
});

describe("Confirm", () => {
  it("gives every system to whom it was marked for in one step, then clears the marks", async () => {
    tools().markSystem(2);
    tools().setTerritoryTo(BLORG);
    tools().markSystem(1);
    tools().setTerritoryTo("unowned");
    tools().markSystem(4);
    expect(await giveMarkedSystems()).toBe(true);
    expect(confirm).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "Batch",
      description: {
        key: "ops.changed_owners",
        args: { systems: { key: "counts.system", args: { n: 3 } } },
      },
      ops: [
        { type: "SetSystemOwner", system: 2, country: UNE },
        { type: "SetSystemOwner", system: 1, country: BLORG },
        { type: "SetSystemOwner", system: 4, country: null },
      ],
    });
    expect(marked()).toEqual({});
  });

  it("runs on Enter while systems are marked", async () => {
    vi.stubGlobal("document", { activeElement: null });
    tools().markSystem(4);
    run("enterSystem", false, effects);
    vi.unstubAllGlobals();
    await until(() => expect(marked()).toEqual({}));
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSystemOwner",
      system: 4,
      country: UNE,
    });
  });

  it("asks when the marks together take an empire's last colonies", async () => {
    vi.mocked(confirm).mockResolvedValue(false);
    tools().markSystem(2);
    tools().markSystem(3);
    expect(await giveMarkedSystems()).toBe(false);
    expect(confirm).toHaveBeenCalledExactlyOnceWith(
      expect.stringContaining("Blorg Commonality would have no colonies left."),
      { title: "Territory", kind: "warning" },
    );
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(marked()).toEqual({ 2: UNE, 3: UNE });
  });

  it("asks nothing when the empire gets a colony back in the same step", async () => {
    tools().markSystem(2);
    tools().markSystem(3);
    tools().setTerritoryTo(BLORG);
    tools().markSystem(0);
    expect(await giveMarkedSystems()).toBe(true);
    expect(confirm).not.toHaveBeenCalled();
  });

  it("counts the colonies an edit before it in the queue moves", async () => {
    tools().markSystem(2);
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({
        delta: {
          systems: [{ ...useGalaxyStore.getState().systems.get(3)!, owner: UNE }],
          countries: [
            empire(UNE, "United Nations of Earth", 2, 3),
            empire(BLORG, "Blorg Commonality", 1, 2),
          ],
        },
      }),
    );
    const before = useEditorStore
      .getState()
      .applyOp({ type: "SetSystemOwner", system: 3, country: UNE });
    await Promise.all([before, giveMarkedSystems()]);
    expect(confirm).toHaveBeenCalledOnce();
  });

  it("holds the marks while the edit is on its way, whatever Esc does", async () => {
    tools().markSystem(1);
    tools().setTerritoryTo(BLORG);
    tools().markSystem(1);
    let land: (result: ReturnType<typeof editResult>) => void = () => {};
    mockedIpc.applyOp.mockReturnValueOnce(new Promise((resolve) => (land = resolve)));
    const giving = giveMarkedSystems();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalled());
    esc();
    expect(marked()).toEqual({ 1: BLORG });
    expect(tools().tool).toBe("territory");
    land(editResult());
    await giving;
    expect(marked()).toEqual({});
  });

  it("keeps the marks and shows why when the core refuses", async () => {
    mockedIpc.applyOp.mockRejectedValue({ kind: "op", message: detail("no outpost there") });
    tools().markSystem(4);
    tools().markSystem(5);
    expect(await giveMarkedSystems()).toBe(false);
    expect(sessionError()).toContain("no outpost there");
    expect(marked()).toEqual({ 4: UNE, 5: UNE });
    expect(tools().givingMarks).toBe(false);
  });

  it("changes nothing when the colonies can't be read", async () => {
    tools().markSystem(2);
    tools().markSystem(3);
    mockedIpc.getSystemDetails.mockRejectedValue({ kind: "entity", message: detail("no such") });
    expect(await giveMarkedSystems()).toBe(false);
    expect(sessionError()).toContain("Couldn't read the marked systems, so nothing changed");
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("sends what an edit before it in the queue leaves marked", async () => {
    tools().markSystem(4);
    tools().markSystem(5);
    const four = useGalaxyStore.getState().systems.get(4)!;
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({ delta: { systems: [{ ...four, owner: UNE }] } }),
    );
    void useEditorStore.getState().applyOp({ type: "SetSystemOwner", system: 4, country: UNE });
    expect(await giveMarkedSystems()).toBe(true);
    await flush();
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetSystemOwner",
      system: 5,
      country: UNE,
    });
  });
});
