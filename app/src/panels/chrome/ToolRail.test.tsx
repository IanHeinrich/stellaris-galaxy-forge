import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { historyEntry as entry, knownProblem, said } from "../../test/builders";
import { buttonIn, elements } from "../../test/elements";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { OPEN_RESULT } from "../../store/fixture";
import { useKnownProblemsStore } from "../../store/knownProblemsStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { GALAXY_SCENE, useSceneStore } from "../../store/sceneStore";
import { useToolStore } from "../../store/toolStore";
import { ToolOptions } from "./ToolOptions";
import { ToolRail } from "./ToolRail";

const rail = () => renderToStaticMarkup(<ToolRail />);

/** The markup of the rail's one button labelled `label`. */
const button = (label: string) => renderToStaticMarkup(buttonIn(<ToolRail />, label)!);

beforeEach(() => {
  useEditorStore.setState({ ...useEditorStore.getInitialState() });
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState(), status: "ready" });
  useToolStore.setState({ ...useToolStore.getInitialState() });
  useKnownProblemsStore.setState({ ...useKnownProblemsStore.getInitialState() });
  useMapChromeStore.setState({ ...useMapChromeStore.getInitialState() });
  useSceneStore.setState({ scene: GALAXY_SCENE });
});

describe("the tool rail", () => {
  it("lists only Select in the system view, with no symmetry, and keeps undo and redo", () => {
    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    expect(rail()).toContain("Paint systems");
    useSceneStore.setState({ scene: { kind: "system", id: 0 } });
    const html = rail();
    const tools = [...html.matchAll(/aria-pressed="[a-z]+" aria-label="([^"]+)"/g)].map(
      (m) => m[1],
    );
    expect(tools).toEqual(["Select"]);
    expect(html).not.toContain('aria-label="Symmetry"');
    expect(html).toContain('aria-label="Undo"');
  });

  it("shows Select pressed, with its key in the tooltip", () => {
    expect(button("Select")).toContain('aria-pressed="true"');
    expect(button("Select")).toContain('title="Select (V)"');
  });

  it("keeps undo and redo at its foot, disabled with nothing to step", () => {
    expect(rail()).toContain('aria-label="History"');
    expect(button("Undo")).toContain("disabled");
    expect(button("Undo")).toContain('title="Undo (Ctrl+Z)"');
    expect(button("Redo")).toContain("disabled");
    expect(button("Redo")).toContain('title="Redo (Ctrl+Y)"');
  });

  it("offers Paint and Erase, with their keys, on a scenario only", () => {
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    expect(rail()).not.toContain("Paint systems");
    expect(rail()).not.toContain("Erase systems");

    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    useToolStore.setState({ tool: "erase" });
    expect(button("Paint systems")).toContain('title="Paint systems (B)"');
    expect(button("Paint systems")).toContain('aria-pressed="false"');
    expect(button("Erase systems")).toContain('title="Erase systems (E)"');
    expect(button("Erase systems")).toContain('aria-pressed="true"');
  });

  it("disables a tool whose edit is turned off, and says why beside the options of one picked", () => {
    const reason = "Turned off for Stellaris 4.7. This edit can make the save crash when it loads.";
    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    useKnownProblemsStore.setState({ problems: [knownProblem({ ops: ["RemoveLanePairs"] })] });
    expect(button("Cut lanes")).toContain("disabled");
    expect(button("Cut lanes"), "the tool's name, then why").toContain(
      `title="Cut lanes (X)\n${reason}"`,
    );

    useToolStore.setState({ tool: "erase", eraseTarget: "lanes" });
    expect(button("Erase systems"), "it erases systems too").not.toContain("disabled");
    expect(renderToStaticMarkup(<ToolOptions />)).toContain(
      `<span class="tool-hint warn">${reason}</span>`,
    );
  });

  it("keeps a tool that adds or removes while either is on, and warns of the lanes one lays", () => {
    const hint = () => renderToStaticMarkup(<ToolOptions />).includes('class="tool-hint warn"');
    const turnOff = (...ops: string[]) =>
      useKnownProblemsStore.setState({ problems: [knownProblem({ ops })] });
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    turnOff("AddFlag");
    expect(button("Flag brush")).not.toContain("disabled");
    turnOff("AddFlag", "RemoveFlag");
    expect(button("Flag brush")).toContain("disabled");

    useFileSessionStore.setState({ kind: "scenario", capabilities: SCENARIO_CAPABILITIES });
    turnOff("AddLanePairs");
    useToolStore.setState({ tool: "paint", laneMode: "off" });
    expect(hint()).toBe(false);
    useToolStore.setState({ laneMode: "nearby" });
    expect(hint()).toBe(true);
    expect(button("Paint systems")).not.toContain("disabled");
    useToolStore.setState({ tool: "shape" });
    expect(hint(), "a shape follows its outline with lanes").toBe(true);
  });

  it("offers Shape after Erase, with its key, on a 4.x save and a scenario, not on a 3.x save", () => {
    useFileSessionStore.setState({
      capabilities: { ...OPEN_RESULT.capabilities, added_systems: false, bulk_add_systems: false },
    });
    expect(rail()).not.toContain("Draw shapes");

    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    expect(button("Draw shapes")).toContain('title="Draw shapes (O)"');

    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    useToolStore.setState({ tool: "shape" });
    expect(button("Draw shapes")).toContain('title="Draw shapes (O)"');
    expect(button("Draw shapes")).toContain('aria-pressed="true"');
    expect(rail()).toMatch(
      /aria-label="Erase systems".*aria-label="Draw shapes".*aria-label="Connect lanes"/,
    );
  });

  it("offers Connect and Cut, with their keys, on a save as on a scenario", () => {
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    useToolStore.setState({ tool: "cut" });
    expect(button("Connect lanes")).toContain('title="Connect lanes (C)"');
    expect(button("Connect lanes")).toContain('aria-pressed="false"');
    expect(button("Cut lanes")).toContain('title="Cut lanes (X)"');
    expect(button("Cut lanes")).toContain('aria-pressed="true"');

    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    expect(rail()).toContain("Connect lanes");
    expect(rail()).toContain("Cut lanes");
  });

  it("offers Spread on R, on a save as on a scenario", () => {
    for (const capabilities of [OPEN_RESULT.capabilities, SCENARIO_CAPABILITIES]) {
      useFileSessionStore.setState({ capabilities });
      useToolStore.setState({ tool: "spread" });
      expect(button("Spread systems")).toContain('title="Spread systems (R)"');
      expect(button("Spread systems")).toContain('aria-pressed="true"');
    }
  });

  it("carries the symmetry button after the tools, showing the setting while it is on", () => {
    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    const off = button("Symmetry");
    expect(off).toContain('aria-pressed="false"');
    expect(off).toContain('title="Symmetry off (Shift+M turns on 4-fold rotation)"');
    expect(off).not.toContain("symmetry-badge");
    expect(rail()).toMatch(/aria-label="Symmetry">.*aria-label="History"/);

    useToolStore.setState({ symmetry: { kind: "mirror", axis: "y" } });
    const mirror = button("Symmetry");
    expect(mirror).toContain('aria-pressed="true"');
    expect(mirror).toContain('title="Symmetry: Mirror left–right (Shift+M turns it off)"');
    expect(mirror).toContain('<span class="symmetry-badge">↔</span>');
    useToolStore.setState({ symmetry: { kind: "rotate", n: 6 } });
    expect(button("Symmetry")).toContain('<span class="symmetry-badge">6</span>');
  });

  it("hides the symmetry control on a save, since symmetry only applies to a scenario", () => {
    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    expect(rail()).toContain('aria-label="Symmetry"');
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    expect(rail()).not.toContain('aria-label="Symmetry"');
  });

  it("opens the symmetry flyout from its button, marking the setting in force", () => {
    expect(button("Symmetry")).toContain('aria-haspopup="menu" aria-expanded="false"');
    expect(rail()).not.toContain('role="menu"');

    buttonIn(<ToolRail />, "Symmetry")!.props.onClick();
    expect(useToolStore.getState().symmetryMenu).toBe(true);
    useToolStore.setState({ symmetry: { kind: "rotate", n: 4 } });
    const html = rail();
    expect(html).toContain('aria-expanded="true"');
    expect(html).toContain('role="menu" aria-label="Symmetry"');
    expect(html).toMatch(/>Off<.*Mirror.*>↔<.*>↕<.*Rotate.*>2<.*>3<.*>4<.*>6<.*>8</);
    expect(button("4-fold rotation")).toContain('aria-checked="true"');
    expect(button("Off")).toContain('aria-checked="false"');
  });

  it("sets the symmetry a flyout choice names and closes, and Escape closes it too", () => {
    useToolStore.setState({ symmetryMenu: true });
    const find = (label: string) =>
      elements(<ToolRail />).find(
        (el): el is ReactElement<{ onClick: (e: unknown) => void }> =>
          (el.props as { "aria-label"?: string })["aria-label"] === label,
      )!;
    find("Mirror top–bottom").props.onClick({ currentTarget: { closest: () => null } });
    expect(useToolStore.getState()).toMatchObject({
      symmetry: { kind: "mirror", axis: "x" },
      symmetryMenu: false,
    });

    useToolStore.setState({ symmetryMenu: true });
    const menu = elements(<ToolRail />).find(
      (el): el is ReactElement<{ onKeyDown: (e: unknown) => void }> =>
        (el.props as { role?: string }).role === "menu",
    )!;
    menu.props.onKeyDown({
      key: "Escape",
      preventDefault: () => undefined,
      stopPropagation: () => undefined,
      currentTarget: { closest: () => null },
    });
    expect(useToolStore.getState().symmetryMenu).toBe(false);
  });

  it("names the edit undo and redo would step", () => {
    useEditorStore.setState({
      history: {
        undo: [entry(1, said("Move Sol")), entry(2, said("Add lane"))],
        redo: [entry(3, said("Cut lane"))],
      },
    });
    expect(button("Undo")).not.toContain("disabled");
    expect(button("Undo")).toContain('title="Undo Set Add lane (Ctrl+Z)"');
    expect(button("Redo")).not.toContain("disabled");
    expect(button("Redo")).toContain('title="Redo Set Cut lane (Ctrl+Y)"');
  });
});

describe("the tool options", () => {
  it("draw nothing while Select is the tool", () => {
    expect(renderToStaticMarkup(<ToolOptions />)).toBe("");
  });
});

describe("the brush options", () => {
  const options = () => renderToStaticMarkup(<ToolOptions />);

  it("leave the symmetry to the rail", () => {
    for (const tool of ["paint", "erase", "connect", "cut"] as const) {
      useToolStore.setState({ tool });
      expect(options()).not.toContain("Symmetry");
    }
  });

  it("give the paint brush its size, density, lanes and lane density", () => {
    useToolStore.setState({ tool: "paint", size: 60, spacing: 20, laneMode: "new" });
    const html = options();
    expect(html).toContain('aria-label="Brush options"');
    expect(html).toContain('aria-label="Brush size" value="60"');
    // Dense is small spacing, so the density slider runs against it, log-mapped for fine control.
    expect(html).toMatch(/aria-label="Density" value="592"/);
    expect(html).toContain(
      'aria-label="Spacing between painted systems in game units" title="Distance between painted systems, in game units" style="--chars:5" value="20"',
    );
    expect(html).toContain('<option value="new" selected="">Among new</option>');
    expect(html).toMatch(/<input type="range"[^>]*aria-label="Lane density"/);
    expect(html).not.toMatch(/disabled=""[^>]*aria-label="Lane density"/);

    useToolStore.setState({ laneMode: "off" });
    expect(options()).toMatch(/disabled=""[^>]*aria-label="Lane density"/);
  });

  it("hatch the density a large brush cannot reach, and say so when the chosen density is cut back", () => {
    useToolStore.setState({ tool: "paint", size: 40, spacing: 25 });
    expect(options()).not.toContain("density-blocked");

    useToolStore.setState({ size: 400, spacing: 60 });
    const within = options();
    expect(within).toContain('class="density-blocked"');
    expect(within).not.toContain("limited by brush size");

    useToolStore.setState({ spacing: 10 });
    const cut = options();
    expect(cut).toContain("limited by brush size");
    expect(cut).toMatch(/title="Distance between painted systems, in game units"[^>]*value="38.3"/);
  });

  it("give the connect brush its size and lane density, and the cut brush its size", () => {
    useToolStore.setState({ tool: "connect", size: 60 });
    const connect = options();
    expect(connect).toContain('aria-label="Brush size" value="60"');
    expect(connect).toMatch(/<input type="range"[^>]*aria-label="Lane density"/);
    expect(connect).not.toMatch(/disabled=""[^>]*aria-label="Lane density"/);

    useToolStore.setState({ tool: "cut" });
    const cut = options();
    expect(cut).toContain('aria-label="Brush size" value="60"');
    expect(cut).not.toContain("Lane density");
  });

  it("give the erase brush its size, target and the specials toggle, which lanes mode disables", () => {
    useToolStore.setState({ tool: "erase" });
    const html = options();
    expect(html).toContain('aria-label="Brush size"');
    expect(html).toContain("Lanes only");
    expect(html).toContain("Also erase special systems");
    expect(html).not.toContain('type="checkbox" disabled=""');

    useToolStore.setState({ eraseTarget: "lanes" });
    expect(options()).toContain('type="checkbox" disabled=""');
  });
});

describe("the height brush", () => {
  const options = () => renderToStaticMarkup(<ToolOptions />);

  it("is offered with its key on a save, never on a scenario", () => {
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    expect(button("Height brush")).toContain('title="Height brush (H)"');
    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    expect(rail()).not.toContain("Height brush");
  });

  it("stays offered with Connect and Cut while the map leans", () => {
    useFileSessionStore.setState({ capabilities: OPEN_RESULT.capabilities });
    useToolStore.setState({ tilt: 30 });
    for (const label of ["Cut lanes", "Connect lanes", "Height brush"]) {
      expect(button(label)).not.toContain("disabled");
    }
  });

  it("gives each mode its own controls and a line on how to use it", () => {
    useToolStore.setState({ tool: "height", heightMode: "set", heightValue: 12.5 });
    const set = options();
    expect(set).toMatch(/>Set<.*>Raise<.*>Ripple<.*>Smooth</);
    expect(set).toMatch(/role="radio" aria-checked="true" title="[^"]*">Set</);
    expect(set).toContain('aria-label="Brush size"');
    expect(set).toMatch(
      /aria-label="Height to set, 0 on the game&#x27;s default plane"[^>]*value="12.5"/,
    );
    expect(set).toContain("Click or drag to set every system under the brush to this height.");

    useToolStore.setState({ heightMode: "raise", raiseStrength: 7 });
    expect(options()).toMatch(/aria-label="Strength" value="7"/);
    expect(options()).toContain("Click or drag to lift systems, most at the centre. Alt lowers.");

    useToolStore.setState({ heightMode: "smooth", smoothStrength: 40 });
    expect(options()).toContain("40%");
    expect(options()).toContain("Drag to even out bumps between neighbours.");
  });

  it("offers the ripple presets and its profile, and a moved slider leaves the preset", () => {
    useToolStore.setState({ tool: "height", heightMode: "ripple" });
    useToolStore.getState().pickRipplePreset("waves");
    const html = options();
    expect(html).toMatch(/>Ripples<.*>Waves<.*>Dome<.*>Crater</);
    expect(html).toMatch(/aria-pressed="true" title="[^"]*">Waves</);
    expect(html).toContain('class="ripple-profile"');
    expect(html).toMatch(/aria-label="Wave spacing" value="90"/);
    expect(html).toMatch(/aria-label="Fade out" value="250"/);

    useToolStore.getState().setRipple({ height: 30 });
    expect(options()).not.toContain('aria-pressed="true"');
  });
});
