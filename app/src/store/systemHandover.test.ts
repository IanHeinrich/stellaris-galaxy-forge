import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/ipc");
vi.mock("../api/events");

import { confirm } from "@tauri-apps/plugin-dialog";
import { detail, planetSummary, systemDetails } from "../test/builders";
import { mockedIpc } from "../test/ipc";
import { openFixtureSave, sessionError } from "./editorFixture";
import { countryNode, editResult, name } from "./fixture";
import { useGalaxyStore } from "./galaxyStore";
import { giveSystem } from "./systemHandover";

const SYS = 2;
const OP = { type: "SetSystemOwner", system: SYS, country: 1 };

/** Empire 3 owns the system and `colonies` colonies, of which `here` are in it. */
function owned(colonies: number, here: number): void {
  const { systems } = useGalaxyStore.getState();
  const system = systems.get(SYS)!;
  useGalaxyStore.setState({
    systems: new Map(systems).set(SYS, {
      ...system,
      name: { ...name("Kel"), literal: true },
      owner: 3,
    }),
    countries: new Map([
      [
        3,
        countryNode({
          id: 3,
          name: name("Blorg Commonality"),
          name_key: "Blorg Commonality",
          colony_count: colonies,
        }),
      ],
    ]),
  });
  const planets = [
    ...Array.from({ length: here }, (_, i) => planetSummary({ id: i, colonised: true, owner: 3 })),
    planetSummary({ id: 90, colonised: true, owner: 5 }),
    planetSummary({ id: 91, colonised: false, owner: null }),
  ];
  mockedIpc.getSystemDetails.mockResolvedValue([systemDetails({ id: SYS, planets })]);
}

beforeEach(async () => {
  vi.clearAllMocks();
  await openFixtureSave();
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

describe("giving a system away", () => {
  it.each([
    ["keeps a colony elsewhere", 3, 2],
    ["has no colony at all", 0, 0],
    ["has no colony there", 1, 0],
  ])("asks nothing when its owner %s", async (_, colonies, here) => {
    owned(colonies, here);
    expect(await giveSystem(SYS, 1)).toBe(true);
    expect(confirm).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(OP);
  });

  it("warns before an empire's last colonies go, and gives them once confirmed", async () => {
    owned(2, 2);
    vi.mocked(confirm).mockResolvedValue(true);
    expect(await giveSystem(SYS, 1)).toBe(true);
    expect(confirm).toHaveBeenCalledExactlyOnceWith(
      expect.stringContaining("Blorg Commonality has no colonies outside Kel."),
      { title: "Kel", kind: "warning" },
    );
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(OP);
  });

  it("makes a system unowned without a question", async () => {
    owned(1, 1);
    expect(await giveSystem(SYS, null)).toBe(true);
    expect(confirm).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({ ...OP, country: null });
  });

  it("gives nothing when the user says no", async () => {
    owned(1, 1);
    vi.mocked(confirm).mockResolvedValue(false);
    expect(await giveSystem(SYS, 1)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("gives nothing when it can't tell what the owner would lose", async () => {
    owned(1, 1);
    mockedIpc.getSystemDetails.mockRejectedValue({ kind: "entity", message: detail("no such") });
    expect(await giveSystem(SYS, 1)).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(sessionError()).toContain("Couldn't read Kel, so it wasn't given away");
  });
});
