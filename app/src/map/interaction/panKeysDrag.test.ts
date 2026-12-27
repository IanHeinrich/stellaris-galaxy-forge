/** Every drag of the Select tool with a pan key held, against the same drag with none. */
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../store/editor/editorEdits", { spy: true });
vi.mock("../../store/fileSessionStore", async (actual) => ({
  ...(await actual<object>()),
  getPaintLayer: () => true,
}));

import type { Op } from "../../generated/Op";
import type { Pt } from "../../lib/geometry/pt";

import { newFeZone } from "../../lib/scenario/feZone";
import { DEFAULT_LAYERS } from "../../lib/visual/layerIds";
import { applyOp, applySymmetric, applyWidened } from "../../store/editor/editorEdits";
import { useEditorStore } from "../../store/editorStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { lanesTo, name, systemNode } from "../../test/builders";
import { stubTextMeasurement } from "../layers/fixture";
import { rotateGizmo } from "../rotateGizmo";
import { current, installControllerHooks, mapOver } from "./controllerHarness";

installControllerHooks();
stubTextMeasurement();

const SYSTEMS = [
  systemNode({ id: 1, x: -100, lanes: lanesTo(2) }),
  systemNode({ id: 2, x: 100, lanes: lanesTo(1) }),
  systemNode({ id: 3, y: 60 }),
  { ...systemNode({ id: 4, x: 0, y: -200 }), fe_zone: newFeZone("e") },
];
/** The middle of the ring system 4 anchors, 40 to its east. */
const ZONE = { x: -40, y: -200 };
const CLOUD = { name: name("Cloud"), x: 200, y: 200, radius: 40, systems: [] };

type Keys = "none" | "before the press" | "after the press";

interface DragCase {
  name: string;
  selection?: number[];
  shiftKey?: boolean;
  from: Pt | "rotate handle" | "pivot";
  to: Pt;
  /** What it does, with no key held too. */
  does: { ops?: string[]; selection?: number[]; pivot?: Pt };
}

const CASES: DragCase[] = [
  { name: "a system", from: { x: 0, y: 60 }, to: { x: 40, y: 90 }, does: { ops: ["MoveSystem"] } },
  {
    name: "a group",
    selection: [1, 3],
    from: { x: 0, y: 60 },
    to: { x: 40, y: 90 },
    does: { ops: ["MoveSystems"] },
  },
  {
    name: "a lane",
    shiftKey: true,
    from: { x: 0, y: 60 },
    to: { x: 100, y: 0 },
    does: { ops: ["AddLane"] },
  },
  {
    name: "a nebula",
    from: { x: 200, y: 200 },
    to: { x: 240, y: 230 },
    does: { ops: ["MoveNebula"] },
  },
  {
    name: "a nebula's edge",
    from: { x: 240, y: 200 },
    to: { x: 270, y: 200 },
    does: { ops: ["SetNebulaRadius"] },
  },
  { name: "a zone", from: ZONE, to: { x: -20, y: -270 }, does: { ops: ["SetFeZone"] } },
  {
    name: "the rotate handle",
    selection: [1, 2, 3],
    from: "rotate handle",
    to: { x: 40, y: 90 },
    does: { ops: ["RotateSystems"] },
  },
  {
    name: "the pivot",
    selection: [1, 2, 3],
    from: "pivot",
    to: { x: 40, y: 90 },
    does: { pivot: { x: 40, y: 90 } },
  },
  {
    name: "a box",
    from: { x: -140, y: -60 },
    to: { x: 130, y: 90 },
    does: { selection: [1, 2, 3] },
  },
  { name: "a lane's ×", from: { x: 0, y: 0 }, to: { x: 30, y: 30 }, does: {} },
];

let ops: Op[] = [];

beforeEach(() => {
  for (const apply of [applyOp, applySymmetric, applyWidened]) {
    vi.mocked(apply)
      .mockReset()
      .mockImplementation(async (source) => {
        const op = typeof source === "function" ? await source() : source;
        if (op) ops.push(op);
        return true;
      });
  }
});

/** Drags `drag` with the pan keys as `keys` says, and answers what it did. */
async function made(drag: DragCase, keys: Keys) {
  ops = [];
  useMapChromeStore.setState({ layers: { ...DEFAULT_LAYERS, nebulae: true, feZones: true } });
  const { cam, surface, positions } = mapOver(SYSTEMS, [], [CLOUD]);
  const selection = drag.selection ?? [];
  useEditorStore.setState({ selection, rotatePivot: null, selectedNebula: 0 });
  const gizmo = rotateGizmo(
    useGalaxyStore.getState().systems,
    { selection, rotatePivot: null },
    cam,
    positions.at,
  );
  const from =
    drag.from === "pivot"
      ? gizmo!.pivot
      : drag.from === "rotate handle"
        ? gizmo!.handle
        : drag.from;
  const a = cam.worldToScreen(from.x, from.y);
  const b = cam.worldToScreen(drag.to.x, drag.to.y);
  const mods = { shiftKey: drag.shiftKey ?? false };
  surface.fire("pointermove", a.x, a.y, { buttons: 0, ...mods });
  surface.fire("pointermove", a.x, a.y, { buttons: 0, ...mods });
  if (keys === "before the press") current().panKeys(true);
  surface.fire("pointerdown", a.x, a.y, { buttons: 1, ...mods });
  if (keys === "after the press") current().panKeys(true);
  surface.fire("pointermove", (a.x + b.x) / 2, (a.y + b.y) / 2, { buttons: 1, ...mods });
  surface.fire("pointermove", b.x, b.y, { buttons: 1, ...mods });
  surface.fire("pointerup", b.x, b.y, { buttons: 0, ...mods });
  await Promise.resolve();
  const { selection: selected, rotatePivot, selectedLane } = useEditorStore.getState();
  current().dispose();
  return { ops, selection: selected, pivot: rotatePivot, lane: selectedLane };
}

describe.each(CASES)("a drag from $name", (drag) => {
  it.each<Keys>(["before the press", "after the press"])(
    "with a pan key down %s does what it does with none",
    async (keys) => {
      const plain = await made(drag, "none");
      expect(plain).toMatchObject({
        ops: (drag.does.ops ?? []).map((type) => ({ type })),
        selection: drag.does.selection ?? drag.selection ?? [],
        pivot: drag.does.pivot ?? null,
        lane: null,
      });
      expect(await made(drag, keys)).toEqual(plain);
    },
  );
});
