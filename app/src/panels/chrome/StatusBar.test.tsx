import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { buttonIn } from "../../test/elements";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
const SHAPE_PREVIEW = vi.hoisted(() => ({ current: null as null | object }));
vi.mock("../../store/shapePreview", async (actual) => ({
  ...(await actual<object>()),
  shapePreview: () => SHAPE_PREVIEW.current,
  useShapePreview: () => SHAPE_PREVIEW.current,
}));
vi.mock("./GameDataPanel", () => ({ GameDataPanel: () => "[game data]" }));

import { DETAILS_DEBOUNCE_MS } from "../../store/batching";
import { bindStores } from "../../store/bindStores";
import { useDetailsStore } from "../../store/detailsStore";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { useSceneStore } from "../../store/sceneStore";
import { useToolStore } from "../../store/toolStore";
import { NO_EXTRAS } from "../../lib/shapes/extras";
import { SHAPE_SPECS } from "../../lib/shapes/specs";
import { armSession, resetStores } from "../../store/storeFixture";
import {
  OPEN_RESULT,
  SCENARIO_RESULT,
  editResult,
  exportReport,
  name,
  planetSummary,
  saveResult,
  systemDetails,
} from "../../store/fixture";
import { bodyLayout, detail } from "../../test/builders";
import { bodySpawn } from "../../test/spawn";
import { mockedIpc } from "../../test/ipc";
import { rolledBody, systemRoll } from "../../test/rolls";
import { openWith } from "../../test/session";
import { patchSystem } from "../inspector/inspectorFixture";
import { StatusBar } from "./StatusBar";

const bar = () => renderToStaticMarkup(<StatusBar />);

/** The bar's button reading `label`, whose `onClick` a test calls in place of a click. */
const button = (label: string) => buttonIn(<StatusBar />, label);

beforeEach(() => {
  SHAPE_PREVIEW.current = null;
  useToolStore.setState({ ...useToolStore.getInitialState() });
  useEditorStore.setState({ ...useEditorStore.getInitialState() });
  useMapChromeStore.setState({ ...useMapChromeStore.getInitialState() });
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState(), status: "ready" });
  useGalaxyStore.getState().clear();
  useGameDataStore.setState({ ...useGameDataStore.getInitialState() });
});

describe("the saved state", () => {
  it("says the clock time the save landed and keeps the backup path in the tooltip", () => {
    useFileSessionStore.setState({
      dirty: false,
      savedAt: new Date(2026, 8, 19, 14, 2).getTime(),
      lastSave: {
        path: "C:/saves/terran.sav",
        cloud: false,
        backup_path: "C:/saves/terran.sav.bak",
        dirty: false,
      },
    });

    const html = bar();
    expect(html).toContain("Saved 14:02");
    expect(html).toContain('title="Backup: C:/saves/terran.sav.bak"');
    expect(html).not.toContain("backup terran");
  });

  it("says when the export landed, with its own backup and what it left out in the tooltip", () => {
    const dropped = exportReport({
      dropped: { wormhole_pairs: 6, gateways: 0, lgates: 1 },
      dropped_summary: detail("6 wormhole pairs, 1 L-Gate"),
    });
    const plain = saveResult({ path: "C:/mods/x.txt", dirty: true });
    const backedUp = saveResult({ path: "C:/mods/x.txt", backup_path: "C:/mods/x.txt.bak" });
    useFileSessionStore.setState({
      dirty: true,
      exportedAt: new Date(2026, 8, 19, 12, 3).getTime(),
      lastExport: { save: plain, report: dropped },
    });
    let html = bar();
    expect(html).toContain("Exported 12:03");
    expect(html).not.toContain("Saved");
    expect(html).toContain('title="Not carried over: 6 wormhole pairs, 1 L-Gate"');

    useFileSessionStore.setState({ lastExport: { save: backedUp, report: dropped } });
    expect(bar()).toContain(
      'title="Backup: C:/mods/x.txt.bak\nNot carried over: 6 wormhole pairs, 1 L-Gate"',
    );

    useFileSessionStore.setState({ lastExport: { save: backedUp, report: exportReport() } });
    html = bar();
    expect(html).toContain("Exported 12:03");
    expect(html).toContain('title="Backup: C:/mods/x.txt.bak"');

    useFileSessionStore.setState({ lastExport: { save: plain, report: exportReport() } });
    html = bar();
    expect(html).toContain("Exported 12:03");
    expect(html).not.toContain("title=");

    useFileSessionStore.setState({
      lastExport: { save: plain, report: exportReport({ fallen_empire_zones: 5 }) },
    });
    html = bar();
    expect(html).toContain('title="Fallen empire zones: 5 automatic"');
  });

  it("keeps the save's backup and the export's apart", () => {
    useFileSessionStore.setState({
      dirty: false,
      savedAt: new Date(2026, 8, 19, 14, 2).getTime(),
      lastSave: saveResult({ path: "C:/saves/terran.sav", backup_path: "C:/saves/terran.sav.bak" }),
      exportedAt: new Date(2026, 8, 19, 14, 5).getTime(),
      lastExport: { save: saveResult({ path: "C:/mods/x.txt" }), report: exportReport() },
    });
    const html = bar();
    expect(html).toContain('title="Backup: C:/saves/terran.sav.bak">Saved 14:02');
    expect(html).toContain('<span class="muted">Exported 14:05');
  });
});

describe("the game data control", () => {
  it("closes the bar, with a document open or not", () => {
    expect(bar()).toMatch(/\[game data\]<\/footer>$/);

    useFileSessionStore.setState({ status: "empty" });
    expect(bar()).toMatch(/\[game data\]<\/footer>$/);
  });
});

describe("the notice", () => {
  it("shows a plain status message, and yields to an error", () => {
    useFileSessionStore.setState({ notice: "Saved into the Paint a Galaxy mod." });
    expect(bar()).toContain('<span class="muted">Saved into the Paint a Galaxy mod.</span>');

    useFileSessionStore.setState({ error: "something went wrong" });
    const html = bar();
    expect(html).toContain('<span class="warn" role="alert" title="something went wrong">');
    expect(html).not.toContain("Saved into the Paint a Galaxy mod.");
  });
});

describe("a failure", () => {
  beforeEach(() => {
    resetStores();
    armSession();
  });

  it("says why a file didn't open, with nothing open", async () => {
    mockedIpc.openDocument.mockRejectedValueOnce(new Error("truncated archive"));
    await useFileSessionStore.getState().openSave("C:/bad.sav");

    expect(bar()).toContain("No save open");
    expect(bar()).toContain('role="alert" title="truncated archive">truncated archive<');
  });

  it("keeps saying a save failed after the next edit", async () => {
    await openWith(OPEN_RESULT, { issues: [] });
    mockedIpc.turnedOffEdits.mockResolvedValue([]);
    mockedIpc.editCrashed.mockResolvedValue(false);
    mockedIpc.stellarisPid.mockResolvedValue(null);
    mockedIpc.save.mockRejectedValueOnce(new Error("disk full"));
    await useFileSessionStore.getState().save();
    expect(bar()).toContain(">The last save failed: disk full<");

    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    await useEditorStore.getState().applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    expect(bar()).toContain(">The last save failed: disk full<");
  });

  it("gives way to the file having gone", async () => {
    await openWith(OPEN_RESULT);
    useFileSessionStore.getState().setError("a refusal");
    await useFileSessionStore
      .getState()
      .noteDiskChange({ path: OPEN_RESULT.path, change: "gone", dirty: false });

    expect(bar()).toContain("was moved or deleted. Save writes it again.");
    expect(bar()).not.toContain("a refusal");
  });
});

describe("the file changed on disk", () => {
  it("shows a badge once the user keeps their changes, until a save after it", () => {
    useFileSessionStore.setState({ diskChange: { change: "changed", kept: false, at: 1000 } });
    expect(bar()).not.toContain("Changed on disk");

    useFileSessionStore.setState({ diskChange: { change: "changed", kept: true, at: 1000 } });
    expect(bar()).toContain("Changed on disk");
    expect(bar()).toContain('title="Saving asks whether to overwrite the other version."');

    useFileSessionStore.setState({ savedAt: 2000 });
    expect(bar()).not.toContain("Changed on disk");
  });
});

describe("the gesture hint", () => {
  it("follows the pointer: idle, a star, a lane under it, and a lane being dragged out", () => {
    expect(bar()).toContain("middle-drag to pan");

    useMapChromeStore.setState({ gesture: "lane" });
    expect(bar()).toContain("click to inspect");

    useEditorStore.setState({ hover: 1 });
    expect(bar()).toContain("drag to move · drag ring to connect");

    useMapChromeStore.setState({ gesture: "connecting" });
    expect(bar()).toContain("release on a system to connect");
  });

  it("names the selected nebula with its members and says what can be dragged", () => {
    useGalaxyStore.setState({
      nebulae: [{ ...OPEN_RESULT.galaxy.nebulae[0], systems: [1, 2, 3, 4, 5] }],
    });
    useEditorStore.getState().selectNebula(0);

    const html = bar();
    expect(html).toContain("Cloud selected · 5 systems");
    expect(html).toContain("drag the centre to move · drag the ring to resize · Del to remove");
  });
});

describe("the held rings", () => {
  it("names what search ringed beside the selection, and the × clears the rings", () => {
    useEditorStore.setState({ selection: [0, 1] });
    useEditorStore.getState().ringSystems([0, 2, 3], "Class G Star");

    const html = bar();
    expect(html).toContain("Class G Star · 3 ringed");
    expect(html).toContain("2 systems selected");

    button("Clear the rings")!.props.onClick();
    expect(useEditorStore.getState().heldRings).toEqual([]);
    expect(bar()).not.toContain("ringed");
  });
});

describe("the pending shape", () => {
  const pending = () => ({
    purpose: { kind: "add" as const },
    shape: SHAPE_SPECS.circle.initial,
    fill: { kind: "outline" as const, count: 22 },
    lanes: { follow: true, mode: "off" as const, islands: false },
    extras: NO_EXTRAS,
    skipNear: true,
    stars: { kind: "random" as const },
    seed: 1,
  });

  it("says nothing without a pending shape, and what placing it adds with one", () => {
    expect(bar()).not.toContain("Circle ·");

    SHAPE_PREVIEW.current = {
      points: Array.from({ length: 22 }, (_, i) => ({ x: i, y: 0 })),
      pairs: Array.from({ length: 22 }, (_, i) => [i, (i + 1) % 22]),
      left: [],
      outside: [],
      overlaps: 0,
      crowded: 0,
      capped: false,
      interleaved: null,
      classes: null,
      arranged: null,
    };
    useToolStore.setState({ pendingShape: pending() });
    const html = bar();
    expect(html).toContain("Circle · 22 systems, 22 lanes");
    expect(html).toContain("Enter places · Esc drops · drag a handle to adjust");
    expect(html).not.toContain("middle-drag to pan");
  });

  it("lists what the shape leaves out as warnings", () => {
    SHAPE_PREVIEW.current = {
      points: [{ x: 0, y: 0 }],
      pairs: [],
      left: [{ at: { x: 1, y: 1 }, blocker: 0 }],
      outside: [{ x: 900, y: 0 }],
      overlaps: 0,
      crowded: 0,
      capped: false,
      interleaved: null,
      classes: null,
      arranged: null,
    };
    useToolStore.setState({ pendingShape: pending() });
    const html = bar();
    expect(html).toContain('<span class="warn">1 left out, too close to existing systems</span>');
    expect(html).toContain('<span class="warn">1 past the edge</span>');
  });
});

describe("the auto-reload notice", () => {
  it("says nothing while the watcher is running", () => {
    useGameDataStore.setState({ autoReloadPaused: false, watching: 3 });
    expect(bar()).not.toContain("Auto-reload paused");
    expect(button("Resume")).toBeUndefined();
  });

  it("says why the watcher holds fewer roots than the game data has", () => {
    useGameDataStore.setState({
      autoReloadPaused: false,
      watching: 1,
      watchReason: detail(
        "could not watch C:/mods/gone: the system cannot find the path specified",
      ),
    });

    const html = bar();
    expect(html).toContain("Auto-reload incomplete");
    expect(html).toContain(
      "could not watch C:/mods/gone: the system cannot find the path specified",
    );
    expect(button("Resume")).toBeUndefined();
  });

  it("says auto-reload is off when no root is watched at all", () => {
    useGameDataStore.setState({
      autoReloadPaused: false,
      watching: 0,
      watchReason: detail("the file watcher could not be started"),
    });
    expect(bar()).toContain("Auto-reload off");
  });

  it("names the file that tripped the breaker, how often, and resumes on the button", () => {
    const resumeAutoReload = vi.fn(async () => undefined);
    useGameDataStore.setState({
      autoReloadPaused: true,
      hotFile: "C:/mods/1/common/country_types/00_country_types.txt",
      hotCount: 10,
      resumeAutoReload,
    });

    const html = bar();
    expect(html).toContain("Auto-reload paused");
    expect(html).toContain(
      "C:/mods/1/common/country_types/00_country_types.txt changed 10 times in a minute; reloads paused",
    );

    button("Resume")!.props.onClick();
    expect(resumeAutoReload).toHaveBeenCalledTimes(1);
  });

  it("carries no tooltip when the pause came with no file, as a page reload does", () => {
    useGameDataStore.setState({ autoReloadPaused: true, hotFile: null });
    const html = bar();
    expect(html).toContain("Auto-reload paused");
    expect(html).not.toContain("title=");
    expect(button("Resume")).toBeDefined();
  });

  it("keeps the badge and its Resume button without a document, the only way back from a pause", () => {
    useFileSessionStore.setState({ status: "empty" });
    useGameDataStore.setState({ autoReloadPaused: true, hotFile: "C:/mods/1/events/one.txt" });

    const html = bar();
    expect(html).toContain("No save open");
    expect(html).toContain("Auto-reload paused");
    expect(button("Resume")).toBeDefined();
  });
});

describe("the system view", () => {
  beforeEach(async () => {
    vi.useFakeTimers();
    resetStores();
    armSession();
    bindStores();
    await openWith(OPEN_RESULT);
    useSceneStore.getState().enterSystem(0);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("counts the system's bodies and belts, and reads the planet or body on the inspector's page", async () => {
    let html = bar();
    expect(html).toContain('<span class="accent">Sol</span>');
    expect(html).toContain("Reading the system…");

    const sun = planetSummary({
      id: 10,
      class: "pc_g_star",
      name: name("Sol"),
      name_key: "Sol",
      layout: bodyLayout({ at: [0, 0], size: { min: 30, max: 30 } }),
    });
    const earth = planetSummary({
      id: 12,
      name: name("Earth"),
      name_key: "Earth",
      layout: bodyLayout({ orbit: { min: 45, max: 45 }, at: [0, -45] }),
    });
    const belts = [
      { kind: "rocky_asteroid_belt", inner_radius: 80 },
      { kind: "icy_asteroid_belt", inner_radius: 120 },
    ];
    mockedIpc.getSystemDetails.mockResolvedValue([
      systemDetails({ id: 0, planets: [sun, earth], belts }),
    ]);
    useDetailsStore.getState().request([0]);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);

    html = bar();
    expect(html).toContain("Sol · 2 bodies · 2 belts");
    expect(html).not.toContain("selected");
    expect(html).toContain("Esc back to galaxy");

    useInspectorStore.getState().open({ ref: { kind: "body", system: 0, id: 12 }, label: "Earth" });
    expect(bar()).toContain("Earth · orbit 45 · angle 270° · drag to move · Shift+arrows nudge");

    useMapChromeStore.getState().setSceneHint("Sol — Alpha Centauri · length 43");
    html = bar();
    expect(html).toContain("Sol — Alpha Centauri · length 43");
    expect(html).not.toContain("Earth · orbit 45");
    expect(html).not.toContain("drag to move");
    useMapChromeStore.getState().setSceneHint(null);
    expect(bar()).toContain("Earth · orbit 45 · angle 270°");

    const inspector = useInspectorStore.getState();
    inspector.popTo(0);
    inspector.open({ ref: { kind: "body", system: 0, id: 12 }, label: "Earth" });
    expect(bar()).toContain("Earth · orbit 45 · angle 270°");
    inspector.popTo(0);
    inspector.open({ ref: { kind: "body", system: 1, id: 12 }, label: "Earth" });
    expect(bar()).not.toContain("Earth · orbit 45");

    useMapChromeStore.setState({ gesture: "lane" });
    expect(bar()).toContain("click to inspect");

    useSceneStore.getState().exitScene();
    expect(bar()).toContain("Sol selected");
  });
});

describe("the system view of a scenario", () => {
  beforeEach(async () => {
    vi.useFakeTimers();
    resetStores();
    armSession();
    await openWith(SCENARIO_RESULT);
    useSceneStore.getState().enterSystem(0);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("reads a body's orbit and angle in the roll the scene draws", async () => {
    const earth = planetSummary({
      id: 12,
      name: name("Earth"),
      name_key: "Earth",
      layout: bodyLayout({
        orbit: { min: 40, max: 60 },
        orbit_step: { min: 40, max: 60 },
        size: { min: 16, max: 16 },
      }),
    });
    mockedIpc.getSystemDetails.mockResolvedValue([
      systemDetails({ id: 0, planets: [earth], with_game_data: true }),
    ]);
    mockedIpc.getSystemRoll.mockImplementation(async (system: number, roll: number) =>
      systemRoll({
        system,
        roll,
        bodies: [rolledBody({ id: 12, orbit: 52 + roll, angle: 30 + roll })],
      }),
    );
    useDetailsStore.getState().request([0]);
    useDetailsStore.getState().requestRoll(0, 0);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);

    useInspectorStore.getState().open({ ref: { kind: "body", system: 0, id: 12 }, label: "Earth" });
    expect(bar()).toContain("Earth · orbit 52 · angle 30°");
    expect(bar()).not.toContain("drag to move");

    useSceneStore.getState().rollAgain();
    useDetailsStore.getState().requestRoll(0, 1);
    await vi.advanceTimersByTimeAsync(0);
    expect(bar()).toContain("Earth · orbit 53 · angle 31°");
  });

  it("reads an unnamed body by the name the game gives it", async () => {
    const unnamed = planetSummary({
      id: 12,
      name: name(""),
      name_key: "",
      class: "pc_gas_giant",
      layout: bodyLayout({ orbit: { min: 115, max: 115 }, size: { min: 20, max: 20 } }),
      spawn: bodySpawn({
        naming: { state: "template", format: "PLANET_NAME_FORMAT", parent: null, numerals: ["I"] },
      }),
    });
    patchSystem(0, { name: { ...name("Riadore"), literal: true } });
    mockedIpc.getSystemDetails.mockResolvedValue([
      systemDetails({ id: 0, planets: [unnamed], with_game_data: true }),
    ]);
    mockedIpc.getSystemRoll.mockResolvedValue(
      systemRoll({ system: 0, roll: 0, bodies: [rolledBody({ id: 12, orbit: 115, angle: 47 })] }),
    );
    useDetailsStore.getState().request([0]);
    useDetailsStore.getState().requestRoll(0, 0);
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);

    useInspectorStore
      .getState()
      .open({ ref: { kind: "body", system: 0, id: 12 }, label: "Riadore I" });
    const html = bar();
    expect(html).toContain("Riadore I · orbit 115 · angle 47°");
    expect(html).not.toContain("Gas Giant");
  });
});
