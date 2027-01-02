import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SystemNode } from "../generated/SystemNode";
import { keyAction, type KeyAction, type KeyLike } from "../lib/keys";
import { layerKey } from "../lib/visual/barMode";
import { LAYER_KEYS, SCENE_LAYER_IDS } from "../lib/visual/layerIds";
import { stubPrefs } from "../test/prefs";

import {
  canGoBack,
  nudgeSelected,
  openSystem,
  rollAgain,
  run,
  toggleLayerKey,
  type CommandEffects,
  pressKey,
} from "./commands";
import { useDetailsStore } from "./detailsStore";
import { applyOp } from "./editor/editorEdits";
import { editor, openFixtureSave, openFixtureScenario, withAddedSystems } from "./editorFixture";
import { useFileSessionStore } from "./fileSessionStore";
import { OPEN_RESULT, editResult, name, planetSummary, systemDetails } from "./fixture";
import { loadGameData } from "./gameDataFixture";
import { useGalaxyStore } from "./galaxyStore";
import { bodyEntry, useInspectorStore, type Entry } from "./inspectorStore";
import { useLayoutStore } from "./app/layoutStore";
import { useMapChromeStore } from "./mapChromeStore";
import { GALAXY_SCENE, currentBarMode, useSceneStore } from "./sceneStore";
import { useToolStore } from "./toolStore";
import { mockedIpc } from "../test/ipc";
import { until } from "../test/wait";
import { questions } from "../test/questions";

const SOL: Entry = { ref: { kind: "system", id: 0 }, label: "Sol" };
const EARTH: Entry = { ref: { kind: "body", system: 452, id: 1207 }, label: "Earth" };
const ALPHA: Entry = { ref: { kind: "system", id: 1 }, label: "Alpha Centauri" };

const effects: CommandEffects = { focusSearch: vi.fn(), browseInitializers: vi.fn() };

const scene = () => useSceneStore.getState();
const tools = () => useToolStore.getState();
const chrome = () => useMapChromeStore.getState();
const labels = () => useInspectorStore.getState().stack.map((e) => e.label);
const inSystem = (id: number) => ({ kind: "system", id });
const GALAXY = { kind: "galaxy" };

function press(key: string): KeyLike {
  return { key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false };
}

/** A key press as the app hands it to the commands: bound, then run. */
function key(name: string): boolean {
  const action: KeyAction | null = keyAction(press(name), false, canGoBack());
  return action !== null && run(action, false, effects);
}

const esc = () => run("clearSelection", false, effects);

/** Removing 6 moves 7 down to 6, as the core reports it. */
function removeSix(seven: SystemNode) {
  mockedIpc.applyOp.mockResolvedValueOnce(
    editResult({
      delta: {
        systems: [{ ...seven, id: 6 }],
        removed: [7],
        renumbered: [
          [6, null],
          [7, 6],
        ],
      },
    }),
  );
  return applyOp({ type: "RemoveSystem", system: 6 });
}

/** The map's canvas, as far as Enter asks about it. */
class Canvas {
  hasAttribute = () => false;
  closest(selector: string): object | null {
    return selector === ".map-host" ? {} : null;
  }
}

/** A button inside `.map-area`, such as a context menu item or a dialog's. */
const BUTTON = {
  hasAttribute: () => false,
  closest: (selector: string) => (selector === ".map-area" ? {} : null),
};
const BODY = {};

function focus(active: object | null): void {
  vi.stubGlobal("document", { activeElement: active, body: BODY, querySelector: () => null });
}

beforeEach(async () => {
  stubPrefs();
  vi.stubGlobal("HTMLCanvasElement", Canvas);
  focus(null);
  await openFixtureSave();
});

describe("entering a system", () => {
  it("selects the system, sets Select and refuses a brush and Shift+M", async () => {
    await openFixtureScenario();
    expect(tools().setTool("paint")).toBe(true);
    const symmetry = tools().symmetry;

    scene().enterSystem(1);

    expect(scene().scene).toEqual(inSystem(1));
    expect(editor().selection).toEqual([1]);
    expect(tools().tool).toBe("select");
    expect(run("paintTool", false, effects)).toBe(false);
    expect(run("cutTool", false, effects)).toBe(false);
    expect(run("toggleSymmetry", false, effects)).toBe(false);
    expect(tools().symmetry).toEqual(symmetry);
    expect(tools().setTool("select")).toBe(true);
  });

  it("closes the menu and the tooltip and clears the galaxy's overlays, keeping the hidden initializers", () => {
    const hidden = new Set(["basic_init_01"]);
    useMapChromeStore.setState({
      contextMenu: { target: { kind: "system", id: 1 }, x: 1, y: 1 },
      addSystemPreview: { x: 0, y: 0, tooClose: false, edge: null },
      tooltip: { x: 1, y: 1, title: "Alpha Centauri", lines: [] },
      lanePreview: [[0, 1]],
      highlightInitializer: "basic_init_01",
      gesture: "lane",
      hiddenInitializers: hidden,
    });
    editor().setHover(1);

    scene().enterSystem(1);

    expect(chrome().contextMenu).toBeNull();
    expect(chrome().addSystemPreview).toBeNull();
    expect(chrome().tooltip).toBeNull();
    expect(chrome().lanePreview).toBeNull();
    expect(chrome().highlightInitializer).toBeNull();
    expect(chrome().gesture).toBeNull();
    expect(chrome().hiddenInitializers).toBe(hidden);
    expect(editor().hover).toBeNull();
  });

  it("entering a neighbour keeps the scene up on the neighbour", () => {
    scene().enterSystem(0);
    scene().enterSystem(1);

    expect(scene().scene).toEqual(inSystem(1));
    expect(editor().selection).toEqual([1]);
  });

  it("the repeats of a held Enter enter nothing, as after one that added the system", async () => {
    await editor().select(2);
    vi.stubGlobal("HTMLElement", class {});
    vi.stubGlobal("Element", class {});
    const enter = { ...press("Enter"), target: null };
    expect(pressKey({ ...enter, repeat: true }, effects)).toBe(false);
    expect(scene().scene).toEqual(GALAXY);

    expect(pressKey({ ...enter, repeat: false }, effects)).toBe(true);
    expect(scene().scene).toEqual(inSystem(2));
  });

  it("Enter with one system selected enters it, on a save or a scenario, and does nothing on two", async () => {
    await editor().setSelection([0, 1], "replace");
    expect(key("Enter")).toBe(false);
    expect(scene().scene).toEqual(GALAXY);

    await editor().select(2);
    expect(key("Enter")).toBe(true);
    expect(scene().scene).toEqual(inSystem(2));

    scene().exitScene();
    await openFixtureScenario();
    await editor().select(2);
    expect(key("Enter")).toBe(true);
    expect(scene().scene).toEqual(inSystem(2));
  });

  it("Enter enters with the canvas or the page focused, and leaves a focused button its own", async () => {
    await editor().select(2);

    focus(BUTTON);
    expect(key("Enter")).toBe(false);
    expect(scene().scene).toEqual(GALAXY);

    focus(BODY);
    expect(key("Enter")).toBe(true);
    expect(scene().scene).toEqual(inSystem(2));

    scene().exitScene();
    focus(new Canvas());
    expect(key("Enter")).toBe(true);
    expect(scene().scene).toEqual(inSystem(2));
  });
});

describe("Roll again", () => {
  it("draws another roll of a scenario system, and starts again from the first on leaving or entering one", async () => {
    await openFixtureScenario();
    rollAgain();
    expect(scene().roll).toBe(0);

    scene().enterSystem(1);
    rollAgain();
    rollAgain();
    expect(scene().roll).toBe(2);

    scene().enterSystem(0);
    expect(scene().roll).toBe(0);
    rollAgain();
    scene().exitScene();
    expect(scene().roll).toBe(0);
  });

  it("does nothing in a save's system", () => {
    scene().enterSystem(0);
    rollAgain();
    expect(scene().roll).toBe(0);
  });
});

describe("going to a body", () => {
  const PROXIMA = 1207;

  function landProxima(): void {
    const proxima = planetSummary({ id: PROXIMA, name: name("Proxima b"), name_key: "Proxima b" });
    useDetailsStore.setState({
      details: new Map([[1, systemDetails({ id: 1, planets: [proxima] })]]),
    });
  }

  it("enters the body's system from its page on the galaxy, selected with its page open and centred", async () => {
    landProxima();
    await editor().select(0);
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().openPage(bodyEntry(1, PROXIMA, "Proxima b"));

    scene().goToBody(1, PROXIMA);

    expect(scene().scene).toEqual(inSystem(1));
    expect(editor().selection).toEqual([1]);
    expect(useInspectorStore.getState().stack.map((e) => e.ref)).toEqual([
      { kind: "system", id: 1 },
      { kind: "body", system: 1, id: PROXIMA },
    ]);
    expect(labels()[1]).toBe("Proxima b");
    expect(scene().bodySelection).toEqual({ system: 1, ids: [PROXIMA] });
    expect(scene().bodyFocus?.id).toBe(PROXIMA);
  });

  it("only selects and centres the body in the system shown, keeping the roll drawn", async () => {
    await openFixtureScenario();
    landProxima();
    scene().enterSystem(1);
    rollAgain();
    const { visit } = scene();

    scene().goToBody(1, PROXIMA);

    expect(scene().visit).toBe(visit);
    expect(scene().roll).toBe(1);
    expect(scene().bodySelection).toEqual({ system: 1, ids: [PROXIMA] });
    const { stack } = useInspectorStore.getState();
    expect(stack[stack.length - 1].ref).toEqual({ kind: "body", system: 1, id: PROXIMA });
    expect(scene().bodyFocus?.id).toBe(PROXIMA);
  });
});

describe("leaving a system", () => {
  it("Esc leaves the scene at once with the dock collapsed, popping the pages with it", async () => {
    useLayoutStore.setState({ tab: "inspector", collapsed: false });
    scene().enterSystem(0);
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().open(EARTH);
    useLayoutStore.setState({ collapsed: true });

    esc();
    expect(scene().scene).toEqual(GALAXY);
    expect(labels()).toEqual(["Sol"]);
    expect(editor().selection).toEqual([0]);

    esc();
    await until(() => expect(editor().selection).toEqual([]));
  });

  it("Backspace pops a crumb, then leaves the scene with none to pop", () => {
    scene().enterSystem(0);
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().open(EARTH);

    key("Backspace");
    expect(labels()).toEqual(["Sol"]);
    expect(scene().scene).toEqual(inSystem(0));

    key("Backspace");
    expect(scene().scene).toEqual(GALAXY);
    expect(editor().selection).toEqual([0]);
    expect(keyAction(press("Backspace"), false, canGoBack())).toBe("deleteSelection");
  });
});

describe("M", () => {
  it("opens the one selected system and goes back to the galaxy, wherever focus is", async () => {
    withAddedSystems();
    await editor().setSelection([6], "replace");

    expect(run("toggleSystemView", false, effects)).toBe(true);
    expect(scene().scene).toEqual(inSystem(6));
    expect(run("toggleSystemView", false, effects)).toBe(true);
    expect(scene().scene).toEqual(GALAXY_SCENE);

    await editor().setSelection([], "replace");
    expect(run("toggleSystemView", false, effects)).toBe(false);
    expect(scene().scene).toEqual(GALAXY_SCENE);
  });
});

describe("the galaxy's keys while a system is up", () => {
  it("Delete, Ctrl+A, Shift+I and the nudge do nothing, and the number keys switch only the scene's own layers", async () => {
    withAddedSystems();
    scene().enterSystem(6);
    const layers = chrome().layers;

    expect(key("Delete")).toBe(true);
    run("selectAll", false, effects);
    run("browseInitializers", false, effects);
    nudgeSelected({ dx: 1, dy: 0 });
    toggleLayerKey(0);
    await Promise.resolve();

    const scenic = chrome().sceneLayers;
    for (const id of SCENE_LAYER_IDS) toggleLayerKey(layerKey(id, "system") - 1);
    expect(chrome().layers).toBe(layers);
    for (const id of SCENE_LAYER_IDS) expect(chrome().sceneLayers[id]).toBe(!scenic[id]);

    expect(questions).not.toHaveBeenCalled();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
    expect(effects.browseInitializers).not.toHaveBeenCalled();
    expect(editor().selection).toEqual([6]);
    expect(scene().scene).toEqual(inSystem(6));

    scene().exitScene();
    toggleLayerKey(LAYER_KEYS.indexOf("details"));
    expect(chrome().layers.details).toBe(!layers.details);
    expect(chrome().sceneLayers.details).toBe(!scenic.details);
  });
});

describe("the number keys", () => {
  it("switch the galaxy's layers, and in a system on either document only the scene's own", async () => {
    expect(currentBarMode()).toBe("save");
    toggleLayerKey(LAYER_KEYS.indexOf("systems"));
    expect(chrome().layers.systems).toBe(false);

    await openFixtureScenario();
    expect(currentBarMode()).toBe("scenario");
    for (const open of [openFixtureSave, openFixtureScenario]) {
      await open();
      scene().enterSystem(0);
      expect(currentBarMode()).toBe("system");

      const { layers, sceneLayers } = chrome();
      toggleLayerKey(LAYER_KEYS.indexOf("systems"));
      expect(chrome().sceneLayers.orbitRadii).toBe(!sceneLayers.orbitRadii);
      expect(chrome().layers).toBe(layers);
    }
  });
});

describe("the master keys", () => {
  it("switch a scenario's groups, and on a save leave the key unclaimed", async () => {
    await loadGameData();
    expect(run("toggleScriptLayers", false, effects)).toBe(false);

    await openFixtureScenario();
    await loadGameData();
    expect(run("toggleScriptLayers", false, effects)).toBe(true);
  });
});

describe("the scene follows the selection", () => {
  it("leaves on jumpTo another system, and stays on jumpTo its own", async () => {
    scene().enterSystem(0);

    await editor().jumpTo(0);
    expect(scene().scene).toEqual(inSystem(0));

    await editor().jumpTo(1);
    expect(scene().scene).toEqual(GALAXY);
    expect(editor().selection).toEqual([1]);
  });

  it("leaves on clearSelection", async () => {
    scene().enterSystem(0);

    await editor().clearSelection();

    expect(scene().scene).toEqual(GALAXY);
  });

  it("leaves on a System link to another system, keeping the pages down to that system's", () => {
    scene().enterSystem(0);
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().open(ALPHA);
    useInspectorStore.getState().open(EARTH);

    openSystem(1);

    expect(scene().scene).toEqual(GALAXY);
    expect(labels()).toEqual(["Sol", "Alpha Centauri"]);
  });

  it("leaves on a focus on another system, and stays on its own and on a pan", () => {
    scene().enterSystem(0);

    editor().focusOn(0);
    editor().panTo(100, 100);
    expect(scene().scene).toEqual(inSystem(0));

    editor().focusOn(1);
    expect(scene().scene).toEqual(GALAXY);
    expect(editor().selection).toEqual([0]);
  });

  it("leaves on an undo that drops the system from the selection", async () => {
    withAddedSystems();
    scene().enterSystem(7);
    mockedIpc.undo.mockResolvedValueOnce(
      editResult({ delta: { systems: [], removed: [7], renumbered: [[7, null]] } }),
    );

    await editor().undo();

    expect(editor().selection).toEqual([]);
    expect(scene().scene).toEqual(GALAXY);
  });

  it("follows a pure renumber onto the system's new id", async () => {
    const [, seven] = withAddedSystems();
    scene().enterSystem(7);

    await removeSix(seven);

    expect(editor().selection).toEqual([6]);
    expect(scene().scene).toEqual(inSystem(6));
  });

  it("stays on the galaxy when an undone removal re-selects the system", async () => {
    const [six, seven] = withAddedSystems();
    scene().enterSystem(6);
    await removeSix(seven);
    expect(scene().scene).toEqual(GALAXY);
    mockedIpc.undo.mockResolvedValueOnce(
      editResult({ delta: { systems: [six, seven], renumbered: [[6, 7]] } }),
    );

    await editor().undo();

    await until(() => expect(editor().selection).toEqual([6]));
    expect(scene().scene).toEqual(GALAXY);
  });

  it("goes back to the galaxy when a document opens or closes", async () => {
    scene().enterSystem(0);
    await useFileSessionStore.getState().openSave(OPEN_RESULT.path);
    expect(scene().scene).toEqual(GALAXY);

    scene().enterSystem(0);
    // The galaxy empties before the selection does, so this sees the reset on close, not the
    // selection being dropped.
    const seen: unknown[] = [];
    const stop = useGalaxyStore.subscribe((state) => {
      if (state.systems.size === 0) seen.push([scene().scene, editor().selection]);
    });
    await useFileSessionStore.getState().close();
    stop();

    expect(seen[0]).toEqual([GALAXY, [0]]);
    expect(scene().scene).toEqual(GALAXY);
  });
});

describe("a body's lock", () => {
  it("is set and taken off by id, and every lock goes when a document opens or closes", async () => {
    scene().lockBody(1207);
    scene().lockBody(1208);
    scene().unlockBody(1208);
    expect([...scene().lockedBodies]).toEqual([1207]);

    await useFileSessionStore.getState().openSave(OPEN_RESULT.path);
    expect(scene().lockedBodies.size).toBe(0);

    scene().lockBody(1207);
    await useFileSessionStore.getState().close();
    expect(scene().lockedBodies.size).toBe(0);
  });

  it("goes when an edit renumbers the systems, and stays through one that does not", async () => {
    const [, seven] = withAddedSystems();
    scene().lockBody(1207);
    mockedIpc.applyOp.mockResolvedValueOnce(editResult());
    await applyOp({ type: "MoveSystem", system: 0, x: 1, y: 1 });
    expect(scene().lockedBodies.has(1207)).toBe(true);

    await removeSix(seven);
    expect(scene().lockedBodies.size).toBe(0);
  });

  it("goes once the details that held its body refresh without it, though the edit renumbered nothing", async () => {
    const [six] = withAddedSystems();
    const bodies = (...ids: number[]) => ids.map((id) => planetSummary({ id }));
    useDetailsStore.setState({
      details: new Map([
        [0, systemDetails({ id: 0, planets: bodies(1207) })],
        [6, systemDetails({ id: 6, planets: bodies(1300, 1301) })],
      ]),
    });
    scene().lockBody(1207);
    scene().lockBody(1300);
    scene().lockBody(1301);
    mockedIpc.undo.mockResolvedValueOnce(
      editResult({ delta: { systems: [six] }, details_stale: [6] }),
    );
    await editor().undo();
    expect(scene().lockedBodies.has(1300)).toBe(true);

    useDetailsStore.setState(({ details }) => ({
      details: new Map(details).set(6, systemDetails({ id: 6, planets: bodies(1301) })),
    }));

    expect([...scene().lockedBodies].sort()).toEqual([1207, 1301]);
  });
});
