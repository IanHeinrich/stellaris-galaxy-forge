import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));

import { bindStores } from "../../../../store/bindStores";
import { useAnomalyPickerStore } from "../../../../store/bodies/anomalyPickerStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { resetStores } from "../../../../store/storeFixture";
import { planetPage } from "../../../../test/builders";
import { drawnBy, lastDrawn } from "../../../../test/drawn";
import { hookHost } from "../../../../test/hookHost";
import { pickerTarget } from "../../../../test/pickerTarget";
import { ANOMALY_PICKER } from "../bodies/sites/AnomalyPicker";
import { EntityPicker } from "./EntityPicker";

bindStores();

beforeEach(() => {
  resetStores();
  useGameDataStore.setState({ status: "ready" });
});

it("gives the focus to the row an add puts in place of its button", async () => {
  const page = { body: {}, activeElement: null as unknown, addEventListener: () => undefined };
  vi.stubGlobal("document", page);
  const target = pickerTarget(planetPage({ id: 40, class: "pc_barren", size: 12 }));
  const host = hookHost(() =>
    drawnBy(() => renderToStaticMarkup(<EntityPicker kind={ANOMALY_PICKER} target={target} />)),
  );
  host.render();
  const button = lastDrawn(({ type }) => type === "button", "the opener") as unknown as {
    ref: { current: object };
    onClick(): void;
  };
  const row = {
    tabIndex: -1,
    hasAttribute: () => true,
    focus: () => (page.activeElement = row),
  };
  const section = {
    isConnected: true,
    closest: () => null,
    querySelector: () => null,
    firstElementChild: row,
    parentElement: null,
  };
  Object.assign(button.ref.current, {
    isConnected: false,
    previousElementSibling: null,
    parentElement: section,
  });

  button.onClick();
  useAnomalyPickerStore.getState().close();
  host.render();
  // The window gives the button its focus back, then the page reads the anomaly and drops the button.
  page.activeElement = button.ref.current;
  host.unmount();
  page.activeElement = page.body;
  await Promise.resolve();
  expect(page.activeElement).toBe(row);
});
