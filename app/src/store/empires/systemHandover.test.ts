import { beforeEach, describe, expect, it, vi } from "vitest";

import type { EditResult } from "../../generated/EditResult";
import { detail, planetSummary, systemDetails } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { flush } from "../../test/flush";
import { later, until } from "../../test/wait";
import { applyOp } from "../editor/editorEdits";
import { openFixtureSave, sessionError } from "../editorFixture";
import { OPEN_RESULT, countryNode, editResult, name } from "../fixture";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { useQuestionStore } from "../questionStore";
import { giveSystem } from "./systemHandover";
import { askedTexts, goOn, questions } from "../../test/questions";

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
    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(OP);
  });

  it("warns before an empire's last colonies go, and gives them once confirmed", async () => {
    owned(2, 2);
    questions.mockImplementation(goOn);
    expect(await giveSystem(SYS, 1)).toBe(true);
    expect(askedTexts()).toEqual([
      expect.stringContaining("Blorg Commonality has no colonies outside Kel."),
    ]);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(OP);
  });

  it("makes a system unowned without a question", async () => {
    owned(1, 1);
    expect(await giveSystem(SYS, null)).toBe(true);
    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({ ...OP, country: null });
  });

  it("gives nothing, and asks nothing, when the file is read again before its turn", async () => {
    owned(1, 1);
    const read = later<typeof OPEN_RESULT>();
    mockedIpc.reloadDocument.mockReturnValueOnce(read.promise);
    const { noteDiskChange, answerDiskChange } = useFileSessionStore.getState();
    await noteDiskChange({ path: OPEN_RESULT.path, change: "changed", dirty: true });
    const noted = answerDiskChange("reload");
    await until(() => expect(mockedIpc.reloadDocument).toHaveBeenCalled());
    const giving = giveSystem(SYS, null);
    read.land(OPEN_RESULT);
    await noted;
    expect(await giving).toBe(false);
    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("gives the system it was asked of when the edit before it renumbers that one", async () => {
    mockedIpc.applyOp.mockResolvedValueOnce(
      editResult({
        delta: {
          systems: [],
          renumbered: [
            [1, null],
            [SYS, 1],
          ],
        },
      }),
    );
    const removing = applyOp({ type: "RemoveSystem", system: 1 });
    expect(await giveSystem(SYS, null)).toBe(true);
    await removing;
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ ...OP, system: 1, country: null });
  });

  it("keeps nothing waiting behind its question: the file closes, and the question goes", async () => {
    owned(1, 1);
    questions.mockReset();
    const giving = giveSystem(SYS, 1);
    await until(() => expect(useQuestionStore.getState().asked).not.toBeNull());
    await useFileSessionStore.getState().close();
    expect(mockedIpc.closeDocument).toHaveBeenCalledOnce();
    expect(useQuestionStore.getState().asked).toBeNull();
    expect(await giving).toBe(false);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("goes, and gives nothing, when an edit lands under it", async () => {
    owned(1, 1);
    questions.mockReset();
    const giving = giveSystem(SYS, 1);
    await until(() => expect(useQuestionStore.getState().asked).not.toBeNull());
    await applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    expect(await giving).toBe(false);
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
  });

  it("asks by what the edit before it leaves the empire", async () => {
    owned(2, 1);
    const landed = later<EditResult>();
    mockedIpc.applyOp.mockReturnValueOnce(landed.promise);
    const editing = applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    questions.mockReturnValue(null);
    const giving = giveSystem(SYS, 1);
    await flush();
    owned(1, 1);
    landed.land(editResult());
    expect(await giving).toBe(false);
    await editing;
    expect(askedTexts()).toHaveLength(1);
    expect(mockedIpc.applyOp).toHaveBeenCalledOnce();
  });

  it("gives nothing when the user says no", async () => {
    owned(1, 1);
    questions.mockReturnValue(null);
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
