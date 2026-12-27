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
import { details, land, open, planet, resetStores } from "../../../inspectorFixture";
import { STAR, WORLD, armStarClasses, landPage, render } from "../bodyPageFixture";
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

describe("a star's landscape", () => {
  const LANDSCAPES = [
    { landscape: "pc_a_star", label: "Class A Star", classes: ["pc_a_star"] },
    { landscape: "pc_junkheap", label: "Junkheap", classes: [] },
    { landscape: "pc_gaia", label: "Gaia World", classes: ["pc_g_star"] },
  ];
  const LANDSCAPE = '<span class="edit-label">Landscape</span>';

  async function arm(over: Partial<PlanetPage> = {}): Promise<void> {
    armStarClasses();
    await open("save");
    useGameDataStore.setState({ planetLandscapes: ready(LANDSCAPES) });
    const page = planetPage({ id: STAR, class: "pc_a_star", size: 30, ...over });
    await land(details({ planets: [planet(STAR, "Alpha", { class: page.class, size: 30 })] }));
    await landPage(page);
  }

  function field() {
    drawnBy(() => render(STAR));
    return drawnField(PickerField, "Landscape");
  }

  it("offers the class's own, then the install's, and a pick sends it", async () => {
    await arm();
    expect(render(STAR)).toContain(LANDSCAPE);
    const { current, items, onPick } = field();
    expect(current.label).toBe("Class A Star (class default)");
    expect(items.map((item) => item.label)).toEqual([
      "Class A Star (class default)",
      "Class A Star",
      "Junkheap",
      "Gaia World",
    ]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    onPick("pc_junkheap");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyLandscape",
      body: STAR,
      landscape: "pc_junkheap",
    });
  });

  it("says under the box, across the page, why its list couldn't be read", async () => {
    await arm();
    useGameDataStore.setState({ planetLandscapes: failed("no landscapes") });
    expect(render(STAR)).toContain(
      '</span><div class="edit-note"><div class="muted" role="status">Couldn&#x27;t read this list: no landscapes ',
    );
  });

  it("keeps it on show while the list is read again, and offers none of the old one", async () => {
    await arm({ landscape: "pc_junkheap" });
    expect(field()).toMatchObject({ current: { label: "Junkheap" }, disabledReason: undefined });

    useGameDataStore.setState({
      planetLandscapes: WAITING,
      heldLists: { planetLandscapes: ready(LANDSCAPES) },
    });
    const { current, items, disabledReason } = field();
    expect(current.label).toBe("Junkheap");
    expect(items.map((item) => item.key)).toEqual(["", "pc_junkheap"]);
    expect(disabledReason).toMatch(/^Reading/);
  });

  it("shows the landscape a star has, and the class's own takes it off", async () => {
    await arm({ landscape: "pc_junkheap" });
    const { current, onPick } = field();
    expect(current.label).toBe("Junkheap");

    mockedIpc.applyOp.mockResolvedValue(editResult());
    onPick("");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyLandscape",
      body: STAR,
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
      "pc_a_star",
      "pc_junkheap",
      "pc_gaia",
    ]);
  });

  it("pictures the class's own by the art the class names", async () => {
    await arm({ class: "pc_g_star" });
    const { current } = field();
    expect(current.label).toBe("Class G Star (class default)");
    expect(current.icon).toMatchObject({ props: { keys: ["landscape:pc_gaia"] } });
  });

  it("is not on a scenario body's page", async () => {
    await open("scenario");
    await landPage(planetPage({ id: WORLD, class: "pc_arctic" }));
    expect(render(WORLD)).not.toContain(LANDSCAPE);
    expect(render(WORLD)).not.toContain("Edit look");
  });
});
