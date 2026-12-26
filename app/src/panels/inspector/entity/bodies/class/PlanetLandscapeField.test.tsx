import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../../test/zustandSnapshot"));

import type { PlanetPage } from "../../../../../generated/PlanetPage";
import { bindStores } from "../../../../../store/bindStores";
import { editResult, planetPage } from "../../../../../store/fixture";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { drawnBy, drawnField } from "../../../../../test/drawn";
import { mockedIpc } from "../../../../../test/ipc";
import { PickerField } from "../../../../EditField";
import { land, open, resetStores } from "../../../inspectorFixture";
import { STAR, WORLD, armStarClasses, landPage, render, stars } from "../bodyPageFixture";
import { ready, failed, WAITING } from "../../../../../lib/read";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("a body's landscape", () => {
  const LANDSCAPES = [
    { landscape: "pc_arctic", label: "Arctic World", classes: ["pc_arctic"] },
    { landscape: "pc_junkheap", label: "Junkheap", classes: [] },
    { landscape: "pc_ringworld", label: "Ringworld", classes: ["pc_ringworld_tech"] },
  ];
  const LANDSCAPE = '<span class="edit-label">Landscape</span>';

  async function arm(over: Partial<PlanetPage> = {}): Promise<void> {
    await open("save");
    useGameDataStore.setState({
      planetLandscapes: ready(LANDSCAPES),
      names: new Map([
        ["pc_arctic", "Arctic World"],
        ["pc_ringworld_tech", "Ring World Section"],
      ]),
    });
    await landPage(planetPage({ id: WORLD, class: "pc_arctic", ...over }));
  }

  function field() {
    drawnBy(() => render(WORLD));
    return drawnField(PickerField, "Landscape");
  }

  it("offers the class's own, then the install's, and a pick sends it", async () => {
    await arm();
    expect(render(WORLD)).toContain(LANDSCAPE);
    const { current, items, onPick } = field();
    expect(current.label).toBe("Arctic World (class default)");
    expect(items.map((item) => item.label)).toEqual([
      "Arctic World (class default)",
      "Arctic World",
      "Junkheap",
      "Ringworld",
    ]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    onPick("pc_junkheap");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyLandscape",
      body: WORLD,
      landscape: "pc_junkheap",
    });
  });

  it("says under the box, across the page, why its list or the models couldn't be read", async () => {
    await arm();
    useGameDataStore.setState({
      planetLandscapes: failed("no landscapes"),
      planetModels: failed("no models"),
    });
    const html = render(WORLD);
    for (const why of ["no models", "no landscapes"]) {
      expect(html).toContain(
        `</span><div class="edit-note"><div class="muted" role="status">Couldn&#x27;t read this list: ${why} `,
      );
    }
  });

  it.each([
    ["Landscape", "Junkheap", ["", "pc_junkheap"]],
    ["Model", "Wreck", ["", "wreck_entity"]],
  ])(
    "keeps the %s on show while its list is read again, and offers none of the old one",
    async (label, name, offered) => {
      const models = ready([
        { entity: "wreck_entity", label: "Wreck", classes: [] },
        { entity: "from_a_mod_entity", label: "Moon", classes: [] },
      ]);
      await arm({ landscape: "pc_junkheap", entity_name: "wreck_entity" });
      useGameDataStore.setState({ planetModels: models });
      const drawn = () => {
        drawnBy(() => render(WORLD));
        return drawnField(PickerField, label);
      };
      expect(drawn()).toMatchObject({ current: { label: name }, disabledReason: undefined });

      useGameDataStore.setState({
        planetLandscapes: WAITING,
        planetModels: WAITING,
        heldLists: { planetLandscapes: ready(LANDSCAPES), planetModels: models },
      });
      const { current, items, disabledReason } = drawn();
      expect(current.label).toBe(name);
      expect(items.map((item) => item.key)).toEqual(offered);
      expect(disabledReason).toMatch(/^Reading/);
    },
  );

  it("shows the landscape a planet has, and the class's own takes it off", async () => {
    await arm({ landscape: "pc_junkheap" });
    const { current, onPick } = field();
    expect(current.label).toBe("Junkheap");

    mockedIpc.applyOp.mockResolvedValue(editResult());
    onPick("");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyLandscape",
      body: WORLD,
      landscape: null,
    });
  });

  it("keeps a landscape the install does not have, by key", async () => {
    await arm({ landscape: "pc_from_a_mod" });
    const { current, items } = field();
    expect(current.label).toBe("pc_from_a_mod");
    expect(items.map((item) => item.key)).toEqual([
      "",
      "pc_from_a_mod",
      "pc_arctic",
      "pc_junkheap",
      "pc_ringworld",
    ]);
  });

  it("pictures the class's own by the art the class names", async () => {
    await arm({ class: "pc_ringworld_tech" });
    const { current } = field();
    expect(current.label).toBe("Ring World Section (class default)");
    expect(current.icon).toMatchObject({ props: { keys: ["landscape:pc_ringworld"] } });
  });

  it("is on a star's page, and not on a scenario body's", async () => {
    armStarClasses();
    await open("save");
    await land(stars());
    await landPage(planetPage({ id: STAR, class: "pc_a_star", size: 30 }));
    expect(render(STAR)).toContain("Star type");
    expect(render(STAR)).toContain(LANDSCAPE);

    await open("scenario");
    await landPage(planetPage({ id: WORLD, class: "pc_arctic" }));
    expect(render(WORLD)).not.toContain(LANDSCAPE);
  });
});
