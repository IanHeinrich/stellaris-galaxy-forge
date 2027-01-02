import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/removalEdits", { spy: true });
import { historyEntry as entry } from "../../test/builders";
import { menuItem } from "../../test/elements";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { deleteSelection } from "../../store/editor/removalEdits";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { SYSTEMS } from "../../store/fixture";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { EditMenuItems } from "./EditMenu";

let dismiss: ReturnType<typeof vi.fn<() => void>>;

const item = (label: string) => menuItem(<EditMenuItems dismiss={dismiss} />, label);

function html(label: string): string {
  return renderToStaticMarkup(item(label));
}

beforeEach(() => {
  dismiss = vi.fn<() => void>();
  useEditorStore.setState({ ...useEditorStore.getInitialState() });
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
  useGalaxyStore.getState().clear();
});

describe("the Edit menu", () => {
  it("shows each command's key beside it", () => {
    expect(html("Undo")).toContain("<kbd>Ctrl+Z</kbd>");
    expect(html("Redo")).toContain("<kbd>Ctrl+Y</kbd>");
    expect(html("Select all")).toContain("<kbd>Ctrl+A</kbd>");
    expect(html("Delete")).toContain("<kbd>Del</kbd>");
  });

  it("offers undo and redo only while the history has a step, named in the tooltip", () => {
    expect(html("Undo")).toContain("disabled=");
    expect(html("Redo")).toContain("disabled=");

    useEditorStore.setState({ history: { undo: [entry(1), entry(2)], redo: [entry(3)] } });
    expect(html("Undo")).not.toContain("disabled=");
    expect(html("Undo")).toContain('title="Undo Set change 2"');
    expect(html("Redo")).toContain('title="Redo Set change 3"');
  });

  it("undoes and closes the menu", () => {
    const undo = vi.fn(async () => undefined);
    useEditorStore.setState({ history: { undo: [entry(1)], redo: [] }, undo });

    item("Undo").props.onClick();
    expect(undo).toHaveBeenCalledTimes(1);
    expect(dismiss).toHaveBeenCalledTimes(1);
  });

  it("deletes what the Delete key would: a lane, a nebula, or a scenario's systems", () => {
    expect(html("Delete")).toContain("disabled=");

    useEditorStore.setState({ selection: [1, 2] });
    expect(html("Delete")).toContain("disabled=");
    useFileSessionStore.setState({ capabilities: SCENARIO_CAPABILITIES });
    expect(html("Delete")).not.toContain("disabled=");
    useEditorStore.setState({ selection: [] });

    vi.mocked(deleteSelection).mockReset().mockResolvedValue(true);
    useEditorStore.setState({ selectedLane: { a: 1, b: 2 } });
    expect(html("Delete")).not.toContain("disabled=");

    item("Delete").props.onClick();
    expect(deleteSelection).toHaveBeenCalledTimes(1);
  });

  it("deletes one system a save already had where the save allows it, and not several", () => {
    const systems = new Map(SYSTEMS.map((s) => [s.id, s]));
    useGalaxyStore.setState({ systems });
    useEditorStore.setState({ selection: [1] });
    useFileSessionStore.setState({ capabilities: SAVE_CAPABILITIES });
    expect(html("Delete")).toContain("disabled=");

    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, delete_systems: true } });
    expect(html("Delete")).not.toContain("disabled=");
    useEditorStore.setState({ selection: [1, 2] });
    expect(html("Delete")).toContain("disabled=");
  });
});
