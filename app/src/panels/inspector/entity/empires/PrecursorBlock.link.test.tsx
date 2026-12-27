import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import { useEmpirePrecursorStore } from "../../../../store/empires/empirePrecursorStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { countryNode } from "../../../../test/builders";
import { forgetDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { toggleGroup } from "../../../../test/groups";
import { hookHost } from "../../../../test/hookHost";
import { PrecursorBlock } from "./PrecursorBlock";

const EMPIRE = countryNode();
const frames: (() => void)[] = [];

const block = () =>
  hookHost(() => {
    forgetDrawn();
    return shown(renderToStaticMarkup(<PrecursorBlock country={EMPIRE} />));
  });
const follow = () => useEmpirePrecursorStore.getState().openBlock(EMPIRE.id, "Test Empire");

beforeEach(() => {
  frames.length = 0;
  vi.stubGlobal("requestAnimationFrame", (run: () => void) => frames.push(run));
  useInspectorStore.setState({ ...useInspectorStore.getInitialState() });
  useEmpirePrecursorStore.setState({
    ...useEmpirePrecursorStore.getInitialState(),
    read: { empires: [{ country: EMPIRE.id, held: [] }], offers: [], taken: [] },
  });
});

it("opens and scrolls to the section once for each link followed", () => {
  follow();
  const host = block();
  host.render();
  expect(host.render()).toMatch(/^▾ Precursors/);
  expect(frames).toHaveLength(1);

  toggleGroup("country.precursors");
  expect(host.render()).toMatch(/^▸ Precursors/);
  // Back from another page, which draws it anew.
  const again = block();
  again.render();
  expect(again.render()).toMatch(/^▸ Precursors/);
  expect(frames).toHaveLength(1);

  follow();
  again.render();
  expect(again.render()).toMatch(/^▾ Precursors/);
  expect(frames).toHaveLength(2);
});
