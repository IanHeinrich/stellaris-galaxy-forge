import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { stubPrefs } from "../test/prefs";

import { SAVE_Y_SIGN } from "../lib/geometry/geometry";
import { mockedIpc } from "../test/ipc";
import { nudgeHasTarget, nudgeSelected, pressKey, run, type CommandEffects } from "./commands";
import { useDetailsStore } from "./detailsStore";
import { openFixtureSave } from "./editorFixture";
import { useEditorStore } from "./editorStore";
import { editResult, OPEN_RESULT, orbitClasses, orbitSystem } from "./fixture";
import { useGameDataStore } from "./gameDataStore";
import { useGalaxyStore } from "./galaxyStore";
import { useMapPlacementStore } from "./pickers/mapPlacementStore";
import { useInitializerBrowserStore } from "./pickers/initializerBrowserStore";
import { bodyEntry, useInspectorStore, type Entry } from "./inspectorStore";
import { useLayoutStore } from "./app/layoutStore";
import { useMapChromeStore } from "./mapChromeStore";
import { useSceneStore } from "./sceneStore";
import { resetStores } from "./storeFixture";
import { until } from "../test/wait";
import { name } from "../test/builders";

const SOL: Entry = { ref: { kind: "system", id: 452 }, label: "Sol" };
const EARTH: Entry = { ref: { kind: "body", system: 452, id: 1207 }, label: "Earth" };

const effects: CommandEffects = {
  focusSearch: vi.fn(),
  browseInitializers: vi.fn(),
};

const stored = new Map<string, string>();

beforeEach(() => {
  resetStores();
  stubPrefs(stored);
});

describe("a key press the window hears", () => {
  const BODY = {};
  const press = (key: string) => ({
    key,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    target: BODY as EventTarget,
  });
  const page = (modal: boolean) => {
    vi.stubGlobal("HTMLElement", class {});
    vi.stubGlobal("Element", class {});
    vi.stubGlobal("document", {
      body: BODY,
      activeElement: BODY,
      querySelector: () => (modal ? {} : null),
    });
  };
  afterEach(() => vi.unstubAllGlobals());

  it("toggles the dock on Ctrl+B", () => {
    page(false);
    useLayoutStore.setState({ collapsed: false });
    expect(pressKey({ ...press("b"), ctrlKey: true }, effects)).toBe(true);
    expect(useLayoutStore.getState().collapsed).toBe(true);
  });

  it("leaves Tab to move focus", () => {
    page(false);
    useLayoutStore.setState({ collapsed: false });
    expect(pressKey(press("Tab"), effects)).toBe(false);
    expect(useLayoutStore.getState().collapsed).toBe(false);
  });

  it("runs no shortcut while a modal dialog is open", () => {
    page(true);
    useLayoutStore.setState({ collapsed: false });
    const focusSearch = vi.fn();
    const held = { ...effects, focusSearch };
    expect(pressKey({ ...press("b"), ctrlKey: true }, held)).toBe(false);
    expect(pressKey(press("/"), held)).toBe(false);
    expect(useLayoutStore.getState().collapsed).toBe(false);
    expect(focusSearch).not.toHaveBeenCalled();
  });

  /** A control with the focus, of the type an input has. */
  function control(tagName: string, type = "text"): EventTarget {
    class Control {
      tagName = tagName;
      type = type;
      isContentEditable = false;
      closest = () => null;
    }
    vi.stubGlobal("HTMLElement", Control);
    return new Control() as unknown as EventTarget;
  }

  it.each([
    ["a checkbox", "INPUT", "checkbox", 1],
    ["a radio button", "INPUT", "radio", 1],
    ["a slider", "INPUT", "range", 1],
    ["a colour", "INPUT", "color", 1],
    ["a list of choices", "SELECT", "select-one", 1],
    ["a text field", "INPUT", "text", 0],
    ["a number", "INPUT", "number", 0],
    ["a text box", "TEXTAREA", "textarea", 0],
  ])(
    "undoes on Ctrl+Z with the focus on %s, unless it is typed in",
    async (_, tag, type, calls) => {
      await openFixtureSave();
      page(false);
      mockedIpc.undo.mockClear();
      mockedIpc.undo.mockResolvedValue(editResult());
      const undo = { ...press("z"), ctrlKey: true, target: control(tag, type) };
      expect(pressKey(undo, effects)).toBe(calls === 1);
      await until(() => expect(mockedIpc.undo).toHaveBeenCalledTimes(calls));
    },
  );

  it("leaves Space to tick a checkbox, and a control the keys that move it", async () => {
    await openFixtureSave();
    page(false);
    mockedIpc.applyOp.mockResolvedValue(editResult());
    useEditorStore.setState({ selection: [1] });
    expect(pressKey({ ...press(" "), target: control("INPUT", "checkbox") }, effects)).toBe(false);
    const shifted = { ...press("ArrowRight"), shiftKey: true };
    for (const type of ["range", "radio"]) {
      expect(pressKey({ ...shifted, target: control("INPUT", type) }, effects)).toBe(false);
    }
    // A list of choices goes to the one whose name starts with the letter.
    expect(pressKey({ ...press("f"), target: control("SELECT") }, effects)).toBe(false);
    expect(pressKey({ ...shifted, target: control("INPUT", "checkbox") }, effects)).toBe(true);
  });
});

describe("clearSelection", () => {
  const esc = (inInput = false) => run("clearSelection", inInput, effects);

  it("gives Esc to the browser, then the dialog, the menu, the drill, the system and the selection", async () => {
    useEditorStore.setState({ selection: [1] });
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useSceneStore.getState().enterSystem(1);
    useInitializerBrowserStore.setState({ open: true });
    useLayoutStore.setState({ openDialog: true, tab: "inspector", collapsed: false });
    useMapChromeStore.getState().openContextMenu({ target: { kind: "system", id: 1 }, x: 1, y: 1 });
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().open(EARTH);

    expect(esc()).toBe(false);
    expect(useInitializerBrowserStore.getState().open).toBe(false);
    expect(useLayoutStore.getState().openDialog).toBe(true);

    esc();
    expect(useLayoutStore.getState().openDialog).toBe(false);
    expect(useMapChromeStore.getState().contextMenu).not.toBeNull();

    esc();
    expect(useMapChromeStore.getState().contextMenu).toBeNull();
    expect(useInspectorStore.getState().stack.map((e) => e.label)).toEqual(["Sol", "Earth"]);

    esc();
    expect(useInspectorStore.getState().stack.map((e) => e.label)).toEqual(["Sol"]);
    expect(useSceneStore.getState().scene).toEqual({ kind: "system", id: 1 });

    esc();
    expect(useSceneStore.getState().scene).toEqual({ kind: "galaxy" });
    expect(useEditorStore.getState().selection).toEqual([1]);

    esc();
    await until(() => expect(useEditorStore.getState().selection).toEqual([]));
  });

  it("drops a planet waiting for its place before anything else in the system view", () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useSceneStore.getState().enterSystem(1);
    useInspectorStore.getState().setRoot(SOL);
    useInspectorStore.getState().open(EARTH);
    useMapPlacementStore.setState({ waiting: { system: 1 } as never });
    esc();
    expect(useMapPlacementStore.getState().waiting).toBeNull();
    expect(useInspectorStore.getState().stack.map((e) => e.label)).toEqual(["Sol", "Earth"]);
    expect(mockedIpc.addBody).not.toHaveBeenCalled();
    esc();
    expect(useInspectorStore.getState().stack.map((e) => e.label)).toEqual(["Sol"]);
  });

  it("clears the rings a star type left on the map before the selection", async () => {
    useEditorStore.setState({ selection: [1] });
    useEditorStore.getState().ringSystems([0, 2], "Class G Star");

    expect(esc()).toBe(false);
    expect(useEditorStore.getState().heldRings).toEqual([]);
    expect(useEditorStore.getState().selection).toEqual([1]);

    esc();
    await until(() => expect(useEditorStore.getState().selection).toEqual([]));
  });

  it("leaves the rings to the galaxy while a system is shown", () => {
    useGalaxyStore.getState().load(OPEN_RESULT.galaxy);
    useSceneStore.getState().enterSystem(1);
    useEditorStore.getState().ringSystems([0, 2], "Class G Star");

    esc();
    expect(useSceneStore.getState().scene).toEqual({ kind: "galaxy" });
    expect(useEditorStore.getState().heldRings).toEqual([0, 2]);

    esc();
    expect(useEditorStore.getState().heldRings).toEqual([]);
  });

  it("leaves everything but the browser standing while a field has the caret", () => {
    useLayoutStore.setState({ openDialog: true });
    useInitializerBrowserStore.setState({ open: true });

    esc(true);
    expect(useInitializerBrowserStore.getState().open).toBe(false);

    esc(true);
    expect(useLayoutStore.getState().openDialog).toBe(true);
  });
});

describe("fitSelection", () => {
  it("frames the selection, and the whole galaxy when there is none", () => {
    const fitted = useEditorStore.getState().fitNonce;
    run("fitSelection", false, effects);
    expect(useEditorStore.getState().fitNonce).toBe(fitted + 1);
    expect(effects.focusSearch).not.toHaveBeenCalled();

    const framed = useEditorStore.getState().fitSelectionNonce;
    useEditorStore.setState({ selection: [1] });
    run("fitSelection", false, effects);

    expect(useEditorStore.getState().fitSelectionNonce).toBe(framed + 1);
  });

  it("frames a nebula selected alone, rather than fitting the whole galaxy", () => {
    const fitted = useEditorStore.getState().fitNonce;
    const framed = useEditorStore.getState().fitSelectionNonce;
    useEditorStore.setState({ selectedNebula: 0 });
    run("fitSelection", false, effects);
    expect(useEditorStore.getState().fitSelectionNonce).toBe(framed + 1);
    expect(useEditorStore.getState().fitNonce).toBe(fitted);
  });
});

describe("Shift+Arrow", () => {
  const SYSTEM = 0;
  const LONE = 5;

  beforeEach(async () => {
    await openFixtureSave();
    useDetailsStore.setState({ details: new Map([[SYSTEM, orbitSystem({ id: SYSTEM })]]) });
    useGameDataStore.setState({ planetClasses: orbitClasses() });
    mockedIpc.applyOp.mockResolvedValue(editResult());
  });

  it("in a system view, steps the inspected body one unit out and leaves the selected systems alone", async () => {
    useEditorStore.setState({ selection: [SYSTEM] });
    useSceneStore.getState().enterSystem(SYSTEM);
    useInspectorStore.getState().openFromMap(bodyEntry(SYSTEM, LONE, "Body"));

    nudgeSelected({ dx: 0, dy: -SAVE_Y_SIGN });
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledOnce());
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "MoveBody",
      system: SYSTEM,
      body: LONE,
      radius: 101,
      angle: expect.closeTo(120, 9),
    });
  });

  it("has something to move with a selection, a selected nebula, or a body's page in a system view", () => {
    expect(nudgeHasTarget()).toBe(false);
    useEditorStore.setState({ selection: [SYSTEM] });
    expect(nudgeHasTarget()).toBe(true);

    useEditorStore.setState({ selection: [], selectedNebula: 0 });
    useGalaxyStore.setState({ nebulae: [] });
    expect(nudgeHasTarget()).toBe(false);
    useGalaxyStore.setState({
      nebulae: [{ name: name("Cloud"), x: 0, y: 0, radius: 40, systems: [] }],
    });
    expect(nudgeHasTarget()).toBe(true);

    useEditorStore.setState({ selection: [SYSTEM], selectedNebula: null });
    useSceneStore.getState().enterSystem(SYSTEM);
    expect(nudgeHasTarget()).toBe(false);
    useInspectorStore.getState().openFromMap(bodyEntry(SYSTEM, LONE, "Body"));
    expect(nudgeHasTarget()).toBe(true);
  });

  it("on the galaxy, moves the selected systems", async () => {
    useEditorStore.setState({ selection: [SYSTEM] });
    nudgeSelected({ dx: 1, dy: 0 });
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledOnce());
    expect(mockedIpc.applyOp).toHaveBeenCalledWith(expect.objectContaining({ type: "MoveSystem" }));
  });
});
