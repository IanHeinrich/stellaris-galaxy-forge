import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { ResearchView } from "../../../generated/ResearchView";
import { useRelicsStore } from "../../../store/empires/relicsStore";
import { countryNode, OPEN_RESULT, SCENARIO_RESULT } from "../../../store/fixture";
import { useInspectorStore } from "../../../store/inspectorStore";
import { useMapChromeStore } from "../../../store/mapChromeStore";
import { holdPage } from "../../../store/pages/pageFixture";
import { armSession, resetStores } from "../../../store/storeFixture";
import { drawnBy, drawnButton } from "../../../test/drawn";
import { openWith } from "../../../test/session";
import { ContextMenu } from "../ContextMenu";

const EMPIRE = countryNode();
const menu = () => renderToStaticMarkup(<ContextMenu />);
const rightClick = (country?: number) =>
  useMapChromeStore
    .getState()
    .openContextMenu({ target: { kind: "space", x: 0, y: 300, country }, x: 0, y: 0 });

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith({ ...OPEN_RESULT, galaxy: { ...OPEN_RESULT.galaxy, countries: [EMPIRE] } });
});

it("opens the empire's page and each part from its territory", () => {
  holdPage("research", EMPIRE.id, {} as ResearchView);
  holdPage("relics", EMPIRE.id, { held: [], elsewhere: [], effects: [] });
  rightClick(EMPIRE.id);
  for (const label of ["Technologies…", "Leaders…", "Edit name, flag and colours…"])
    expect(menu()).toContain(`>${label}</button>`);

  drawnBy(menu);
  drawnButton("Relics…").onClick();
  expect(useRelicsStore.getState().country).toBe(EMPIRE.id);
  expect(useMapChromeStore.getState().contextMenu).toBeNull();

  rightClick(EMPIRE.id);
  drawnBy(menu);
  drawnButton("Open empire").onClick();
  expect(useInspectorStore.getState().stack.at(-1)?.ref).toEqual({
    kind: "country",
    id: EMPIRE.id,
  });
});

it("leaves out what the empire can't have", () => {
  holdPage("research", EMPIRE.id, null);
  holdPage("relics", EMPIRE.id, null);
  rightClick(EMPIRE.id);
  expect(menu()).toContain("Open empire");
  expect(menu()).not.toContain("Technologies…");
  expect(menu()).not.toContain("Relics…");
});

it("names no empire outside a territory", async () => {
  rightClick();
  expect(menu()).not.toContain("Open empire");
  await openWith(SCENARIO_RESULT);
  rightClick(EMPIRE.id);
  expect(menu()).not.toContain("Open empire");
});
