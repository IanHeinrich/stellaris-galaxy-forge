import type { Capabilities } from "../generated/Capabilities";
import { supports, type CapabilityFlag } from "./capabilities";
import { editsFlags, type FlagHolderKind } from "./gameFlags";
import type { GuidePlace } from "./guideLinks";
import type { MessageKey } from "./i18n";
import type { BrushTool } from "./brush/brushTools";

/**
 * What a left-drag on the map does: select and edit in place (ADR 0003), one brush (ADR 0005),
 * draw a shape, or mark systems for another owner.
 */
export type Tool = "select" | BrushTool | "shape" | "territory";

/** Where a tool's "?" opens the guide, and whether it sits on the options' first heading rather than at the row's end. */
export interface ToolHelp {
  place: GuidePlace;
  onHeading: boolean;
}

/** A "?" at the end of the options row. */
const atEnd = (place: GuidePlace): ToolHelp => ({ place, onHeading: false });

/** What the open document must support for a tool: a capability, or flags on one kind of holder. */
export type ToolNeeds = CapabilityFlag | { flags: FlagHolderKind };

export interface ToolEntry {
  id: Tool;
  /** The key that picks the tool, as `KeyboardEvent.key` gives it without Shift. */
  key: string;
  label: MessageKey;
  /** The tool's "?"; null for a tool with no options row. */
  help: ToolHelp | null;
  /** What the open document must support for the tool to be offered; null for every kind. */
  requires: ToolNeeds | null;
}

const ENTRIES: Record<Tool, Omit<ToolEntry, "id">> = {
  select: { key: "v", label: "tools.tool.select", help: null, requires: null },
  paint: {
    key: "b",
    label: "tools.tool.paint",
    help: atEnd("paintBrushes"),
    requires: "create_systems",
  },
  erase: {
    key: "e",
    label: "tools.tool.erase",
    help: atEnd("paintBrushes"),
    requires: "create_systems",
  },
  shape: {
    key: "o",
    label: "tools.tool.shape",
    help: { place: "shapes", onHeading: true },
    requires: "bulk_add_systems",
  },
  connect: { key: "c", label: "tools.tool.connect", help: atEnd("laneBrushes"), requires: null },
  cut: { key: "x", label: "tools.tool.cut", help: atEnd("laneBrushes"), requires: null },
  height: {
    key: "h",
    label: "tools.tool.height",
    help: atEnd("heightBrush"),
    requires: "system_heights",
  },
  spread: { key: "r", label: "tools.tool.spread", help: atEnd("spreadBrush"), requires: null },
  flag: {
    key: "g",
    label: "tools.tool.flag",
    help: atEnd("flagBrush"),
    requires: { flags: "system" },
  },
  territory: {
    key: "t",
    label: "tools.tool.territory",
    help: { place: "territory", onHeading: true },
    requires: "set_system_owner",
  },
};

/** The tools in the rail's order. */
export const TOOLS: readonly ToolEntry[] = (Object.keys(ENTRIES) as Tool[]).map((id) => ({
  id,
  ...ENTRIES[id],
}));

/** A tool's row in `TOOLS`. */
export const TOOL_ENTRY: Record<Tool, ToolEntry> = Object.fromEntries(
  TOOLS.map((t) => [t.id, t]),
) as Record<Tool, ToolEntry>;

/** Whether a document with `capabilities` takes `tool`. */
export function toolTakes(capabilities: Capabilities, tool: Tool): boolean {
  const needs = ENTRIES[tool].requires;
  if (needs === null || typeof needs === "string")
    return supports(capabilities, needs ?? undefined);
  return editsFlags(capabilities, needs.flags);
}
