import type { OpName, Sends } from "../../lib/knownProblems";
import { shapePath, type PlacementPath } from "../../lib/placement/rules";
import { takesCentre } from "../../lib/shapes/extras";
import { hasEdgeRow } from "../../lib/shapes/placement";
import type { ShapePreview, ShapeSettings } from "../../lib/shapes/types";
import type { Tool } from "../../lib/tools";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useShapePreview } from "../../store/shapePreview";
import { useToolStore } from "../../store/toolStore";
import { rememberedFor } from "../../store/toolStore.shape";

/** The op that writes a shape's systems into a document. */
const PLACE_SENDS = {
  statements: "AddSystems",
  rolled: "AddSystemFromSpec",
} as const satisfies Record<PlacementPath, OpName>;

/** The ops that add systems by `op`, with the lanes laid beside them when `lanes`. */
function placed(op: OpName, lanes: boolean): Sends {
  return lanes ? [op, "AddLanePairs"] : op;
}

/** Every op Place sends for `preview`, or Arrange for one that moves the selection. */
export function shapeSends(path: PlacementPath, { arranged, pairs }: ShapePreview): Sends {
  if (arranged === null) return placed(PLACE_SENDS[path], pairs.length > 0);
  return [
    ...(arranged.cut.length > 0 ? (["RemoveLanePairs"] as const) : []),
    "MoveSystems",
    ...(arranged.added.length > 0 ? (["AddLanePairs"] as const) : []),
  ];
}

/** Whether a shape drawn with `settings` lays lanes. */
function laysLanes(settings: ShapeSettings): boolean {
  const { shape, fill, lanes, extras } = settings;
  return (
    lanes.mode !== "off" ||
    (lanes.follow && hasEdgeRow(shape, fill)) ||
    (extras.centre === "spokes" && takesCentre(settings, "add"))
  );
}

/** What a stroke of each tool sends, as its options stand; null for a tool that sends none of its own. */
export function useToolSends(): Record<Tool, Sends | null> {
  const eraseTarget = useToolStore((s) => s.eraseTarget);
  const paintsLanes = useToolStore((s) => s.laneMode !== "off");
  const memory = useToolStore((s) => s.shapeMemory);
  const preview = useShapePreview();
  const path = useFileSessionStore((s) => shapePath(s.capabilities));
  const shape =
    path &&
    (preview
      ? shapeSends(path, preview)
      : placed(PLACE_SENDS[path], laysLanes(rememberedFor(memory))));
  return {
    select: null,
    paint: placed("AddSystems", paintsLanes),
    erase: eraseTarget === "lanes" ? "RemoveLanePairs" : "RemoveSystems",
    shape,
    connect: "AddLanePairs",
    cut: "RemoveLanePairs",
    height: "SetSystemHeights",
    spread: "MoveSystems",
    flag: "AddFlag",
    territory: "SetSystemOwner",
  };
}

/** What picking each tool leads to, however its options stand; null for one that sends nothing. */
export function useToolOpens(): Record<Tool, Sends | null> {
  const path = useFileSessionStore((s) => shapePath(s.capabilities));
  return {
    select: null,
    paint: "AddSystems",
    erase: { opens: ["RemoveSystems", "RemoveLanePairs"] },
    shape: path && PLACE_SENDS[path],
    connect: "AddLanePairs",
    cut: "RemoveLanePairs",
    height: "SetSystemHeights",
    spread: "MoveSystems",
    flag: { opens: ["AddFlag", "RemoveFlag"] },
    territory: "SetSystemOwner",
  };
}
