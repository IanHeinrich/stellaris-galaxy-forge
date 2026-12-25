import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
// The star icons and deposit art come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { bindStores } from "../../../store/bindStores";
import { editResult, planetPage, starClassView } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { open, resetStores } from "../inspectorFixture";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../../test/drawn";
import { shown } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { TextField } from "../../EditField";
import {
  WORLD,
  EMPIRE,
  EMPIRE_NODE,
  landPage,
  render,
  NEKKAR_COLONY,
  armColonyData,
} from "./bodyPageFixture";
import { detail, name } from "../../../test/builders";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("a colony's page", () => {
  it("offers its name, size and class to edit, then shows the owner, designation, date and pops", async () => {
    await open("save");
    useGalaxyStore.setState({ countries: new Map([[EMPIRE, EMPIRE_NODE]]) });
    await landPage(NEKKAR_COLONY);
    armColonyData();

    const html = render(WORLD);
    expect(html).toContain('<span class="edit-label">Class</span>');
    expect(html).toContain("Tropical World");
    expect(html).not.toMatch(/<span class="k">Class<\/span>/);
    expect(html).not.toMatch(/<span class="k">Size<\/span>/);
    expect(html).toMatch(/<input type="number"[^>]*aria-label="Size"[^>]*value="16"/);
    expect(html).toContain("Within a month the game demolishes districts over a lowered cap.");
    expect(html.match(/class="edit-field [^"]*"/g)).toEqual([
      'class="edit-field edit-text"',
      'class="edit-field edit-text"',
      'class="edit-field edit-toggle"',
      'class="edit-field edit-text combo-box disabled"',
      'class="edit-field dp-open"',
      'class="edit-field dp-open"',
      'class="edit-field dp-open"',
      'class="edit-field dp-open"',
      'class="edit-field dp-open"',
      'class="edit-field edit-text combo-box"',
      'class="edit-field edit-key-sample"',
    ]);
    expect(html).toMatch(/<input type="text" aria-label="Name"/);
    expect(html).toContain("+ Add modifier…");
    expect(html).toContain("+ Add archaeological site…");
    expect(html).toContain("Add deposit");
    expect(html).toContain("+ Add anomaly…");
    expect(html.match(/pl-dep-remove/g)).toHaveLength(3);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    drawnBy(() => render(WORLD));
    const nameField = drawnField(TextField, "Name") as { onCommit(v: string): void };
    nameField.onCommit(" Nova Terra ");
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "RenameBody",
      body: WORLD,
      name: { Literal: "Nova Terra" },
    });
    expect(html).toContain("Colony");
    expect(html).toContain('title="Open the empire&#x27;s page"');
    expect(html).toContain("Ti Zru Conservers");
    expect(html).toContain("Fallen Empire Colony");
    expect(html).toContain("2200.01.01");
    expect(shown(html)).toContain("Pops 1,600 Ti-Zru › 800 Synthetic › 800 Colony");
    expect(html).toContain('title="Open the colony&#x27;s page"');
    expect(html).toContain("#29");
    for (const left of ["Stability", "Housing", "Amenities", "Habitab"]) {
      expect(html).not.toContain(left);
    }
    expect(html).not.toContain("radius 60");
    expect(html).not.toContain("Controller");
    expect(html.indexOf("Deposits")).toBeLessThan(html.indexOf("Colonised"));
    expect(html.indexOf("Colonised")).toBeLessThan(html.indexOf("About"));
  });
});

describe("a colony's species", () => {
  it("each open their page, those of one name told apart by id", async () => {
    await open("save");
    useGalaxyStore.setState({ countries: new Map([[EMPIRE, EMPIRE_NODE]]) });
    const { colony } = NEKKAR_COLONY;
    if (colony === null) throw new Error("a colony");
    const species = [
      { id: 7, name: name("SPEC_Korinth"), pops: 1500 },
      { id: 9, name: name("SPEC_Korinth"), pops: 60 },
      { id: 12, name: name(""), pops: 40 },
    ];
    await landPage({ ...NEKKAR_COLONY, colony: { ...colony, species } });

    const html = drawnBy(() => render(WORLD));
    expect(shown(html)).toContain("Pops 1,600 Korinth › #7 1,500 Korinth › #9 60 Species #12 › 40");
    (
      lastDrawn(
        ({ props }) => props.title === "Open the species' page" && "onOpen" in props,
        "a species",
      ) as {
        onOpen(): void;
      }
    ).onOpen();
    expect(useInspectorStore.getState().stack.at(-1)).toEqual({
      ref: { kind: "species", id: 12 },
      label: "Species #12",
    });
  });
});

describe("a colony's removal and a planet's deletion", () => {
  /** Nekkar I of the 4.4 sample. */
  const COLONY = planetPage({
    id: WORLD,
    name: name("NAME_Nekkar_I"),
    name_key: "NAME_Nekkar_I",
    class: "pc_tropical",
    owner: EMPIRE,
    controller: EMPIRE,
    colony: {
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
    },
  });

  it("offers Remove colony in the colony's section and Delete planet below the moons, apart", async () => {
    await open("save");
    await landPage(COLONY);

    const html = render(WORLD);
    expect(html).toContain(">Remove colony</button>");
    expect(html).toContain(">Delete planet</button>");
    expect(html.indexOf("Remove colony")).toBeLessThan(html.indexOf("About"));
    expect(html.indexOf("About")).toBeLessThan(html.indexOf("Delete planet"));
    expect(mockedIpc.checkOp).toHaveBeenCalledWith({ type: "RemoveColony", body: WORLD });
    expect(mockedIpc.checkOp).toHaveBeenCalledWith({ type: "DeleteBody", body: WORLD });
  });

  it("asks with the pops and the buildings that go", async () => {
    await open("save");
    await landPage(COLONY);
    mockedIpc.checkOp.mockResolvedValue(null);
    render(WORLD);
    await vi.advanceTimersByTimeAsync(0);
    drawnBy(() => render(WORLD));
    mockedIpc.getPlanetPage.mockResolvedValue(COLONY);
    drawnButton("Remove colony").onClick();
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.confirm.mock.calls.map(([question]) => question)).toEqual([
      "Remove the colony on Nekkar I? It goes with 1,600 pops, 9 buildings, its defence armies and any orbital ring. The planet stays, with no owner.",
    ]);
  });

  it("shows why the core refuses, and disables the action", async () => {
    await open("save");
    await landPage(COLONY);
    const refusal =
      "the colony on planet 100 cannot be removed: a megastructure stands on or around it, which has not been tried in game";
    mockedIpc.checkOp.mockImplementation(async (op) =>
      op.type === "RemoveColony" ? detail(refusal) : null,
    );
    render(WORLD);
    await vi.advanceTimersByTimeAsync(0);
    expect(render(WORLD)).toContain(refusal);

    const html = render(WORLD);
    expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Remove colony<\/button>/);
    expect(html).not.toMatch(/<button[^>]*disabled=""[^>]*>Delete planet<\/button>/);
  });

  it("offers neither on a save's star", async () => {
    await open("save");
    await landPage({ ...planetPage({ id: WORLD }), class: "pc_g_star" });
    useGameDataStore.setState({
      starClasses: new Map([starClassView("sc_g", "pc_g_star")].map((v) => [v.key, v])),
    });
    const html = render(WORLD);
    expect(html).not.toContain("Delete planet");
    expect(html).not.toContain("Remove colony");
  });
});
