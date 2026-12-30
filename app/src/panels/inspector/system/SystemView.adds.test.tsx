import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { usePlanetMoveStore } from "../../../store/bodies/planetMoveStore";
import { bindStores } from "../../../store/bindStores";
import { useKnownProblemsStore } from "../../../store/file/knownProblemsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore } from "../../../store/inspectorStore";
import { useMapPlacementStore } from "../../../store/pickers/mapPlacementStore";
import { knownProblem, saveMeta } from "../../../test/builders";
import { drawnBy, drawnButton } from "../../../test/drawn";
import { systemSpawn } from "../../../test/spawn";
import { details, land, open, overview, planet, resetStores, SYSTEM } from "../inspectorFixture";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

const ADDS = [
  "+ Add…",
  "+ Add planet…",
  "+ Add belt…",
  "+ Add megastructure…",
  "+ Add ambient object…",
  "+ Add modifier…",
  "Add zone",
];

/** The add buttons `html` has, in the page's order, and those among them that are off. */
function adds(html: string): { all: string[]; off: string[] } {
  const found = [...html.matchAll(/<button([^>]*)>([^<]*)<\/button>/g)]
    .map(([, attributes, text]) => ({ text, off: attributes.includes('disabled=""') }))
    .filter(({ text }) => ADDS.includes(text));
  return { all: found.map((b) => b.text), off: found.filter((b) => b.off).map((b) => b.text) };
}

const TARKIN = details({ planets: [planet(100, "Tarkin")] });
const SAVE_ADDS = ["+ Add…", "+ Add planet…", "+ Add belt…", "+ Add megastructure…"];

describe("the add buttons of a system's page", () => {
  it("are those of planets, belts and megastructures in a save, each at the foot of its list, empty or not", async () => {
    await open("save");
    await land(details());
    expect(adds(overview())).toEqual({ all: SAVE_ADDS, off: [] });
    await land(TARKIN);
    const html = overview();
    expect(adds(html)).toEqual({ all: SAVE_ADDS, off: [] });
    expect(html.indexOf(">+ Add planet…<")).toBeGreaterThan(html.indexOf("Tarkin"));

    useInspectorStore.setState({ tab: "contents" });
    expect(adds(overview()).all).toEqual(["+ Add…", "+ Add planet…", "+ Add megastructure…"]);
  });

  it("are those of megastructures, ambient objects and modifiers in a scenario, and Add zone where the mod has zones", async () => {
    await open("scenario");
    await land(details({ spawn: systemSpawn() }));
    const placed = ["+ Add megastructure…", "+ Add ambient object…", "+ Add modifier…"];
    expect(adds(overview())).toEqual({ all: ["+ Add…", ...placed], off: [] });
    useFileSessionStore.setState({ painted: true });
    expect(adds(overview()).all).toEqual(["+ Add…", "Add zone", ...placed]);
  });

  it("are none in a save from before 4.0, which says why once", async () => {
    await open("save");
    useFileSessionStore.setState({
      meta: saveMeta({ version: "Cepheus v3.4.5" }),
      capabilities: {
        ...SAVE_CAPABILITIES,
        geometry: false,
        add_bodies: false,
        add_megastructures: "none",
      },
    });
    await land(TARKIN);
    const html = overview();
    expect(adds(html).all).toEqual([]);
    const why = "This edit needs a save from Stellaris 4.0 or later. This save is from 3.4.5.";
    expect(html.split(why)).toHaveLength(2);
  });

  it("are off without game data, each with why under it, but for the belt's, which takes the first belt's kind", async () => {
    await open("save");
    useGameDataStore.setState({ status: "idle", planetClasses: new Map(), summary: null });
    await land(details({ belts: [{ kind: "icy_asteroid_belt", inner_radius: 120 }] }));
    const html = drawnBy(overview);
    expect(adds(html)).toEqual({
      all: SAVE_ADDS,
      off: ["+ Add planet…", "+ Add megastructure…"],
    });
    expect(html).toContain(">Load game data to add a planet or moon.<");
    expect(html).toContain(">Load game data to add a megastructure.<");

    drawnButton("+ Add belt…").onClick();
    expect(useMapPlacementStore.getState().waiting).toMatchObject({
      system: SYSTEM,
      belt: "icy_asteroid_belt",
    });
  });

  it("are off one by one as an edit is turned off, with the reason", async () => {
    await open("save");
    await land(TARKIN);
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["AddBelt"] })] });
    const html = overview();
    expect(adds(html).off).toEqual(["+ Add belt…"]);
    expect(html).toMatch(/\+ Add belt…<\/button><\/div><div class="edit-note">[^<]*4\.7/);
  });
});

it("pastes copied planets from the page, and offers no paste of cut ones on their own system's", async () => {
  await open("save");
  await land(TARKIN);
  const paste = vi.fn(() => Promise.resolve(true));
  const cut = { planets: [100], targets: new Map(), from: SYSTEM };
  usePlanetMoveStore.setState({ cut, paste } as never);
  expect(overview()).not.toContain(">Paste");

  usePlanetMoveStore.setState({
    cut: null,
    copy: { planets: [{ name: "Regganus III" }], copies: [{}] },
  } as never);
  const html = drawnBy(overview);
  expect(html).toContain(">Paste Regganus III here</button>");
  drawnButton("Paste Regganus III here").onClick();
  expect(paste).toHaveBeenCalledWith(SYSTEM, null);
});
