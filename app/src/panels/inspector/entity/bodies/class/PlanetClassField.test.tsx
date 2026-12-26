import { t } from "../../../../../lib/i18n";
import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The star icons and deposit art come from the map's texture cache, which no test renderer can fill.
vi.mock("../../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../../test/zustandSnapshot"));

import type { PlanetPage } from "../../../../../generated/PlanetPage";
import { bindStores } from "../../../../../store/bindStores";
import { planetClassView, editResult, name, planetPage } from "../../../../../store/fixture";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { land, open, resetStores } from "../../../inspectorFixture";
import { escaped as escapedText } from "../../../../../test/elements";
import { drawnBy, drawnField, lastDrawn } from "../../../../../test/drawn";
import { Icon } from "../../../../parts";
import { mockedIpc } from "../../../../../test/ipc";
import { PickerField } from "../../../../EditField";
import { MODEL_TITLE } from "../../../../../lib/details/planetModel";
import { CLASS_FIXED, CLASS_LOOK_NOTE } from "../../../../../lib/details/planetClass";
import { STAR, WORLD, EMPIRE, armStarClasses, stars, landPage, render } from "../bodyPageFixture";
import { ready } from "../../../../../lib/read";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("a planet's model", () => {
  const MODELS = [
    { entity: "ocean_paradise_planet_01_entity", label: "Ocean Paradise", classes: ["pc_ocean"] },
    { entity: "arctic_planet_earth_entity", label: "Earth", classes: ["pc_arctic"] },
  ];
  const MODEL = '<span class="edit-label">Model</span>';

  async function arm(over: Partial<PlanetPage> = {}): Promise<void> {
    await open("save");
    useGameDataStore.setState({
      planetModels: ready(MODELS),
      names: new Map([["pc_arctic", "Arctic World"]]),
    });
    await landPage(planetPage({ id: WORLD, class: "pc_arctic", ...over }));
  }

  it("offers Default, then the class's usual models, then the others, and a pick sends it", async () => {
    await arm();
    const html = drawnBy(() => render(WORLD));
    expect(html).toContain(MODEL);
    expect(html).toContain(escapedText(t(MODEL_TITLE)));
    const field = drawnField(PickerField, "Model");
    expect(field.current.label).toBe("Default");
    expect(field.items.map((item) => [item.label, item.group])).toEqual([
      ["Default", undefined],
      ["Earth", "Usual for Arctic World"],
      ["Ocean Paradise", "Other models"],
    ]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    field.onPick("ocean_paradise_planet_01_entity");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyModel",
      body: WORLD,
      entity: "ocean_paradise_planet_01_entity",
    });
  });

  it("shows the model a planet has, and Default takes it off", async () => {
    await arm({ entity_name: "ocean_paradise_planet_01_entity" });
    drawnBy(() => render(WORLD));
    const field = drawnField(PickerField, "Model");
    expect(field.current.label).toBe("Ocean Paradise");

    mockedIpc.applyOp.mockResolvedValue(editResult());
    field.onPick("");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyModel",
      body: WORLD,
      entity: null,
    });
  });

  it("offers no model to a star or on a scenario", async () => {
    armStarClasses();
    await open("save");
    await land(stars());
    await landPage(planetPage({ id: STAR, class: "pc_a_star", size: 30 }));
    expect(render(STAR)).toContain("Star type");
    expect(render(STAR)).not.toContain(MODEL);

    await open("scenario");
    await landPage(planetPage({ id: WORLD, class: "pc_arctic" }));
    expect(render(WORLD)).not.toContain(MODEL);
  });
});

describe("a planet's class", () => {
  const CLASS = '<span class="edit-label">Class</span>';

  async function arm(over: Partial<PlanetPage> = {}): Promise<void> {
    await open("save");
    useGameDataStore.setState({
      names: new Map([
        ["pc_arctic", "Arctic World"],
        ["pc_ocean", "Ocean World"],
        ["pc_barren", "Barren World"],
        ["pc_cosmogenesis_world", "Synaptic Lathe"],
      ]),
      planetClasses: new Map(
        [
          planetClassView("pc_arctic", false, null, { change: "any", models: 3 }),
          planetClassView("pc_ocean", false, null, { change: "any", models: 3 }),
          planetClassView("pc_barren", false, null, { habitable: false, models: 3 }),
          planetClassView("pc_ark", false, null, { change: "never" }),
          planetClassView("pc_habitat", false, null, {
            change: { structure: { district_set: "habitat", model: "orbital_habitat" } },
            becomes: ["pc_cosmogenesis_world"],
          }),
          planetClassView("pc_cosmogenesis_world", false, null, {
            change: { structure: { district_set: "cosmogenesis", model: "orbital_habitat" } },
          }),
        ].map((c) => [c.key, c]),
      ),
    });
    await landPage(planetPage({ id: WORLD, class: "pc_arctic", ...over }));
  }

  it("offers the classes the planet may take, says the look resets, and a pick sends it", async () => {
    await arm();
    const html = drawnBy(() => render(WORLD));
    expect(html).toContain(CLASS);
    expect(html).toContain(escapedText(t(CLASS_LOOK_NOTE)));
    expect(html).not.toContain('<span class="k">Class</span>');
    const field = drawnField(PickerField, "Class");
    expect(field.current.label).toBe("Arctic World");
    expect(field.items.map((item) => [item.label, item.group])).toEqual([
      ["Ocean World", "Habitable"],
      ["Barren World", "Other"],
    ]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    field.onPick("pc_barren");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyClass",
      body: WORLD,
      from: { class: "pc_arctic", change: "any", models: 3 },
      to: { class: "pc_barren", change: "uncolonised", models: 3 },
    });
  });

  it("shows each class's planet disc first, in the list and as the current value", async () => {
    await arm();
    drawnBy(() => render(WORLD));
    const field = drawnField(PickerField, "Class");
    const keysOf = (icon: ReactNode) => {
      drawnBy(() => renderToStaticMarkup(<>{icon}</>));
      return (lastDrawn((el) => el.type === Icon, "the class icon") as { keys: string[] }).keys;
    };
    expect(keysOf(field.current.icon)[0]).toBe("planet_disc:pc_arctic");
    expect(field.items.map((item) => keysOf(item.icon)[0])).toEqual([
      "planet_disc:pc_ocean",
      "planet_disc:pc_barren",
    ]);
  });

  it("offers a colony only the classes open to colonies", async () => {
    // Nekkar I of the 4.4 sample.
    const colony = {
      id: 29,
      colonised: "2200.01.01",
      final_designation: "col_fe_colony",
      designation: null,
      pops: 1600,
      species: [
        { id: 20, name: name("SPEC_Ti-Zru"), pops: 800 },
        { id: 22, name: name("NAME_Synthetic"), pops: 800 },
      ],
      districts: [
        { kind: "district_city", level: 4 },
        { kind: "district_generator", level: 2 },
        { kind: "district_mining", level: 2 },
      ],
      zones: ["zone_default", "zone_industrial", "zone_energy", "zone_minerals"],
      buildings: [
        "building_ancient_palace",
        "building_fe_dome",
        "building_micro_forge",
        "building_affluence_emporium",
        "building_dimensional_replicator",
        "building_class_4_singularity",
        "building_energy_nexus",
        "building_fe_mine_2",
        "building_mineral_purification_hub",
      ],
    };
    await arm({ owner: EMPIRE, controller: EMPIRE, colony });
    drawnBy(() => render(WORLD));
    const field = drawnField(PickerField, "Class");
    expect(field.items.map((item) => item.key)).toEqual(["pc_ocean"]);
  });

  it("warns of what a habitat's colony loses in a class it is offered", async () => {
    const lost = { districts: 7, every_district: true, buildings: 2 };
    await arm({ class: "pc_habitat", class_losses: [{ class: "pc_cosmogenesis_world", lost }] });
    const html = drawnBy(() => render(WORLD));
    const field = drawnField(PickerField, "Class");
    expect(field.items.map((item) => item.label)).toEqual(["Synaptic Lathe"]);
    const line = "⚠ Changing the class to Synaptic Lathe removes all 7 districts and 2 buildings.";
    expect(html).toContain(line);
  });

  it("warns of nothing where a colony loses nothing", async () => {
    await arm({ class: "pc_habitat" });
    expect(render(WORLD)).not.toContain("⚠");
  });

  it("keeps an ark's class, and offers no class on a scenario", async () => {
    await arm({ class: "pc_ark" });
    drawnBy(() => render(WORLD));
    const field = drawnField(PickerField, "Class");
    expect(field.items).toEqual([]);
    expect(render(WORLD)).toContain(escapedText(t(CLASS_FIXED)));
    expect(render(WORLD)).not.toContain(escapedText(t(CLASS_LOOK_NOTE)));

    await open("scenario");
    await landPage(planetPage({ id: WORLD, class: "pc_arctic" }));
    expect(render(WORLD)).not.toContain(CLASS);
  });
});
