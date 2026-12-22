import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/events");

import { openFixtureSave } from "../../store/editorFixture";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useToolStore } from "../../store/toolStore";
import { countryNode, name, placedNode } from "../../test/builders";
import { installControllerHooks, key, mapOver } from "./controllerHarness";

installControllerHooks();

const UNE = 1;
const BLORG = 2;

const tools = () => useToolStore.getState();
const marked = () => [...tools().marks.keys()];
const tooltip = () => useMapChromeStore.getState().tooltip?.title ?? null;

/** Three Blorg systems in a row, 100 apart, the tool giving them to the UNE. */
function row() {
  const at = (id: number, x: number) => ({
    ...placedNode(id, x, 0),
    name: { ...name(`S${id}`), literal: true },
    owner: BLORG,
  });
  const map = mapOver([at(1, -100), at(2, 0), at(3, 100)]);
  useGalaxyStore.setState({
    countries: new Map(
      [countryNode({ id: UNE, name: name("UNE"), name_key: "UNE" })]
        .concat(countryNode({ id: BLORG, name: name("Blorg"), name_key: "Blorg" }))
        .map((country) => [country.id, country]),
    ),
  });
  useToolStore.setState({ tool: "territory", territoryTo: UNE });
  const screen = (x: number, y = 0) => map.cam.worldToScreen(x, y);
  return { ...map, screen };
}

beforeEach(async () => {
  await openFixtureSave();
});

describe("the Territory tool on the map", () => {
  it("marks the system clicked and takes its mark off on the next click", () => {
    const { surface, screen } = row();
    const star = screen(0);
    surface.fire("pointerdown", star.x, star.y);
    surface.fire("pointerup", star.x, star.y);
    expect(marked()).toEqual([2]);
    surface.fire("pointerdown", star.x, star.y);
    surface.fire("pointerup", star.x, star.y);
    expect(marked()).toEqual([]);
  });

  it("marks every system a drag crosses, though the pointer jumped over them", () => {
    const { surface, screen } = row();
    const from = screen(-130);
    const to = screen(130);
    surface.fire("pointerdown", from.x, from.y);
    surface.fire("pointermove", to.x, to.y, { buttons: 1 });
    surface.fire("pointerup", to.x, to.y);
    expect(marked()).toEqual([1, 2, 3]);
    expect(tools().markStroke).toBeNull();
  });

  it("puts the marks back when Esc cancels the drag", () => {
    const { surface, screen } = row();
    tools().markSystem(3);
    const from = screen(-130);
    const to = screen(30);
    surface.fire("pointerdown", from.x, from.y);
    surface.fire("pointermove", to.x, to.y, { buttons: 1 });
    expect(marked()).toEqual([3, 1, 2]);
    key("keydown", "Escape")();
    surface.fire("pointerup", to.x, to.y);
    expect(marked()).toEqual([3]);
  });

  it("names the system under the pointer, who has it and who it is marked for", () => {
    const { surface, screen } = row();
    const star = screen(0);
    const empty = screen(50, 80);
    surface.fire("pointermove", star.x, star.y);
    expect(tooltip()).toBe("S2 · Blorg");
    surface.fire("pointerdown", star.x, star.y);
    expect(tooltip()).toBeNull();
    surface.fire("pointerup", star.x, star.y);
    expect(tooltip()).toBe("S2 · Blorg → UNE");
    surface.fire("pointermove", empty.x, empty.y);
    expect(tooltip()).toBeNull();
  });
});
