import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { FallenPower } from "../../generated/FallenPower";
import { startWarInHeaven, useHeavenStore } from "../../store/empires/heavenStore";
import { countryNode, editResult, OPEN_RESULT } from "../../store/fixture";
import { holdPage } from "../../store/pages/pageFixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { name } from "../../test/builders";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { HeavenDialog } from "./HeavenDialog";

const named = (id: number, called: string) =>
  countryNode({ id, name: name(called), name_key: called });
const power = (country: number, over: Partial<FallenPower> = {}): FallenPower => ({
  country,
  kind: "ordinary",
  awake: false,
  unfit: null,
  ...over,
});
const hold = (...fallen: FallenPower[]) =>
  holdPage("warInHeaven", null, { stage: "none", dlc: true, fallen });
const drawn = () => renderToStaticMarkup(<HeavenDialog />);

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith({
    ...OPEN_RESULT,
    galaxy: {
      ...OPEN_RESULT.galaxy,
      countries: [named(1, "Techarus Continuity"), named(2, "Tiyal Remnant")],
    },
  });
  useHeavenStore.getState().open();
});

it("puts a machine empire first and leaves it out of the rivals", () => {
  hold(power(1), power(2, { kind: "machine" }));
  const html = drawn();
  expect(html.indexOf("Tiyal Remnant")).toBeLessThan(html.indexOf("Techarus Continuity"));
  expect(html).toContain("Set it up");
});

it("asks only for the rival once one is awake", () => {
  hold(power(1, { awake: true }), power(2));
  const html = drawn();
  expect(html).toContain("Techarus Continuity is awake already");
  expect(html).not.toContain("Wakes first");
});

it("lists what the save lacks in place of the choice", () => {
  hold(power(1));
  const html = drawn();
  expect(html).not.toContain("Set it up");
  expect(html).toMatch(/class="unmet".*Two fallen empires/);
});

it("closes once the war is in the save, and stays open when it is refused", async () => {
  mockedIpc.applyOp.mockRejectedValueOnce(new Error("no"));
  expect(await startWarInHeaven(2, 1)).toBe(false);
  expect(useHeavenStore.getState().shown).toBe(true);
  mockedIpc.applyOp.mockResolvedValueOnce(editResult());
  expect(await startWarInHeaven(2, 1)).toBe(true);
  expect(useHeavenStore.getState().shown).toBe(false);
});
