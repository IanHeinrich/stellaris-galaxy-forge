import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { EditResult } from "../../generated/EditResult";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import { bindStores } from "../../store/bindStores";
import { editResult, SCENARIO_RESULT } from "../../store/fixture";
import { drawnButton } from "../../test/drawn";
import { shown } from "../../test/elements";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import {
  METAL,
  openPicker,
  openSave,
  picker,
  press,
  RATLINGS_KEY,
  REFUSED,
  render,
  ROLL,
  SEDDOM,
} from "./windowFixture";

bindStores();

beforeEach(openSave);

/** Holds back the next answer of `showNewSystems`. */
function holdPicture() {
  let answer!: (systems: PlacedSystem[]) => void;
  let refuse!: (reason: Error) => void;
  mockedIpc.showNewSystems.mockReturnValueOnce(
    new Promise((done, fail) => {
      answer = done;
      refuse = fail;
    }),
  );
  return { answer, refuse };
}

const shownWith = () =>
  mockedIpc.showNewSystems.mock.calls.map(([seed, , , , extras]) => [seed, extras]);
const addedWith = () =>
  mockedIpc.addSpecialSystem.mock.calls.map(([seed, , , , extras]) => [seed, extras]);

/** The window with `key` highlighted and shown. */
async function openShown(key: string) {
  await openPicker({ x: -50, y: -20 });
  picker().highlight(key);
  await until(() => expect(picker().shown?.key).toBe(key));
}

describe("Place while a roll is on its way", () => {
  it("waits for the shuffled system, then adds that one", async () => {
    await openShown(METAL.layout.key);
    const held = holdPicture();
    picker().shuffle();
    press("Enter");
    await flush();
    expect(shownWith()).toHaveLength(2);
    expect(addedWith()).toEqual([]);

    held.answer([]);
    await until(() => expect(picker().point).toBeNull());
    expect(addedWith()).toEqual([shownWith()[1]]);
    expect(addedWith()[0][0]).not.toBe(shownWith()[0][0]);
  });

  it("waits for the system without its extras once the option is cleared", async () => {
    await openShown(SEDDOM.layout.key);
    const held = holdPicture();
    picker().setExtras(false);
    render();
    drawnButton("Place").onClick();
    await flush();
    expect(addedWith()).toEqual([]);

    held.answer([]);
    await until(() => expect(picker().point).toBeNull());
    expect(addedWith()).toEqual([shownWith()[1]]);
    expect(addedWith()[0][1]).toBe(false);
  });

  it("rolls a row just highlighted at once, and adds what is shown", async () => {
    await openPicker({ x: -50, y: -20 });
    const held = holdPicture();
    picker().highlight(METAL.layout.key);
    press("Enter");
    expect(shownWith()).toHaveLength(1);
    await flush();
    expect(addedWith()).toEqual([]);

    held.answer([]);
    await until(() => expect(picker().point).toBeNull());
    expect(shownWith()).toHaveLength(1);
    expect(addedWith()).toEqual(shownWith());
  });

  it("adds nothing once the player shuffles, moves on or closes instead", async () => {
    const instead = [
      () => picker().shuffle(),
      () => picker().highlight(SEDDOM.layout.key),
      () => picker().setExtras(false),
      () => picker().close(),
    ];
    for (const act of instead) {
      await openPicker({ x: -50, y: -20 });
      picker().highlight(null);
      const held = holdPicture();
      picker().highlight(METAL.layout.key);
      press("Enter");
      act();
      held.answer([]);
      await flush();
    }
    expect(addedWith()).toEqual([]);
  });

  it("adds nothing where the roll can't be made, and says why", async () => {
    await openShown(METAL.layout.key);
    const held = holdPicture();
    picker().shuffle();
    press("Enter");
    held.refuse(new Error("no such star"));
    await until(() => expect(render()).toContain(">no such star</div>"));
    await flush();
    expect(addedWith()).toEqual([]);
    expect(picker().point).not.toBeNull();
  });

  it("waits for a cluster's systems, and adds them only where each one fits", async () => {
    let answer!: (roll: ClusterRoll) => void;
    const hold = () =>
      mockedIpc.rollSpecialCluster.mockReturnValueOnce(new Promise((done) => (answer = done)));
    await openPicker({ x: -50, y: -20 });
    hold();
    picker().highlight(RATLINGS_KEY);
    render();
    expect(drawnButton("Place").disabled).toBe(false);
    drawnButton("Place").onClick();
    answer(REFUSED);
    await until(() => expect(picker().roll).not.toBeNull());
    await flush();
    expect(mockedIpc.addSpecialCluster).not.toHaveBeenCalled();

    hold();
    picker().shuffle();
    press("Enter");
    answer(ROLL);
    await until(() => expect(picker().point).toBeNull());
    expect(mockedIpc.addSpecialCluster.mock.calls.map(([seed]) => seed)).toEqual([
      mockedIpc.rollSpecialCluster.mock.calls[1][0],
    ]);
  });
});

describe("Place pressed twice", () => {
  it("adds one system, and a held Enter none", async () => {
    await openWith(SCENARIO_RESULT);
    await openPicker({ x: 3, y: 0 });
    picker().highlight(METAL.layout.key);
    await until(() => expect(picker().shown).not.toBeNull());
    press("Enter", true);
    await flush();
    expect(addedWith()).toHaveLength(0);

    let added!: (result: EditResult) => void;
    mockedIpc.addSpecialSystem.mockReturnValueOnce(new Promise((done) => (added = done)));
    press("Enter");
    press("Enter");
    await flush();
    added(editResult({ delta: { systems: [] } }));
    await until(() => expect(picker().point).toBeNull());
    await flush();
    expect(addedWith()).toHaveLength(1);
  });
});

describe("a cluster whose picture can't be made", () => {
  it("says why, won't be placed, and can be shuffled", async () => {
    mockedIpc.showNewSystems.mockRejectedValueOnce(new Error("no such star"));
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().failed).toBe("no such star"));
    const html = render();
    expect(html.match(/no such star<\/div>/g)).toHaveLength(1);
    expect(drawnButton("Place")).toMatchObject({ disabled: true, title: "no such star" });

    drawnButton("Shuffle").onClick();
    await until(() => expect(picker().shown).not.toBeNull());
    expect(shown(render())).not.toContain("no such star");
    expect(drawnButton("Place").disabled).toBe(false);
  });

  it("says once why its systems couldn't be rolled", async () => {
    mockedIpc.rollSpecialCluster.mockRejectedValueOnce(new Error("busy"));
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().failed).toBe("busy"));
    expect(render().match(/busy<\/div>/g)).toHaveLength(1);
    expect(drawnButton("Place").disabled).toBe(true);
  });
});
