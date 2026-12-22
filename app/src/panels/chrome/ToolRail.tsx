import type { ReactNode } from "react";
import { documentCapabilities } from "../../lib/capabilities";
import { shortcutLabel, toolAction } from "../../lib/keys";
import { TOOLS, toolTakes, type Tool } from "../../lib/tools";
import { barShows } from "../../lib/visual/barMode";
import { t } from "../../lib/i18n";
import { redo, undo } from "../../store/commands";
import { nextRedo, nextUndo, useEditorStore } from "../../store/editorStore";
import { useT } from "../../store/languageStore";
import { useCanEdit, useFileSessionStore } from "../../store/fileSessionStore";
import { useBarMode } from "../../store/sceneStore";
import { useToolStore } from "../../store/toolStore";
import { EditButton } from "../EditControls";
import { Glyph } from "../Glyph";
import { HeightMark } from "../HeightMark";
import { SymmetryControl } from "./SymmetryControl";
import { useToolOpens } from "./toolSends";
import "./chrome.css";

function RailGlyph({ children }: { children: ReactNode }) {
  return <Glyph className="rail-icon">{children}</Glyph>;
}

const ICONS: Record<Tool, ReactNode> = {
  select: (
    <RailGlyph>
      <path d="M4 2.5v10.2l2.9-2.7 2 4.2 1.8-.9-2-4.1 3.9-.3Z" fill="currentColor" />
    </RailGlyph>
  ),
  paint: (
    <RailGlyph>
      <path d="m13.5 2.5-6 6.5" />
      <path d="M7.5 9c-1.6-.5-3.2.4-3.5 2-.2 1.2-.8 2-1.5 2.5 2.4.6 5.5-.4 5.8-2.6Z" />
      <circle cx="11" cy="12.5" r=".6" fill="currentColor" />
      <circle cx="13.5" cy="10" r=".6" fill="currentColor" />
    </RailGlyph>
  ),
  erase: (
    <RailGlyph>
      <path d="M9.5 2.5 14 7l-6.5 6.5H4.5l-2-2Z" />
      <path d="m6 6 4.5 4.5" />
      <path d="M7.5 13.5h6" />
    </RailGlyph>
  ),
  shape: (
    <RailGlyph>
      <circle cx="5.5" cy="5.5" r="3" />
      <path d="M8.5 8.5h5v5h-5Z" />
    </RailGlyph>
  ),
  connect: (
    <RailGlyph>
      <circle cx="3.5" cy="11.5" r="1.5" />
      <circle cx="8" cy="4.5" r="1.5" />
      <circle cx="12.5" cy="11.5" r="1.5" />
      <path d="m4.3 10.2 2.9-4.4M8.8 5.8l2.9 4.4M5 11.5h6" />
    </RailGlyph>
  ),
  cut: (
    <RailGlyph>
      <circle cx="4" cy="12" r="1.8" />
      <circle cx="12" cy="12" r="1.8" />
      <path d="M5.2 10.6 11 2.5M10.8 10.6 5 2.5" />
    </RailGlyph>
  ),
  height: (
    <RailGlyph>
      <HeightMark />
    </RailGlyph>
  ),
  spread: (
    <RailGlyph>
      <circle cx="8" cy="8" r="1.2" fill="currentColor" />
      <path d="M8 5.5v-4M8 10.5v4M5.5 8h-4M10.5 8h4" />
      <path d="m6.5 3 1.5-1.5L9.5 3M6.5 13l1.5 1.5L9.5 13M3 6.5 1.5 8 3 9.5M13 6.5l1.5 1.5-1.5 1.5" />
    </RailGlyph>
  ),
  flag: (
    <RailGlyph>
      <path d="M4 14.5V2" />
      <path d="M4 2.5h8.5l-2 3 2 3H4" />
    </RailGlyph>
  ),
  territory: (
    <RailGlyph>
      <path d="M3 4.8 8 2.4l5 3.2-.8 6.4-5.6 1.6-3.2-4Z" />
      <path d="m4.8 9.6 4.8-5.6M7.2 12l4.8-5.6" />
    </RailGlyph>
  ),
};

/** A button's tooltip: what it does, then its key. */
function titled(what: string, key: string): string {
  return t("chrome.shortcut.titled", { label: what, key });
}

/**
 * The map's tools down its left edge, the symmetry after them, and undo and redo at the foot
 * (ADR 0005). The bar's mode says which of the tools and whether the symmetry show.
 */
export function ToolRail() {
  const t = useT();
  const tool = useToolStore((s) => s.tool);
  const setTool = useToolStore((s) => s.setTool);
  const capabilities = useFileSessionStore(documentCapabilities);
  const opens = useToolOpens();
  const mode = useBarMode();
  const symmetryShown = useCanEdit("symmetry") && barShows(mode, "symmetry");
  const brushes = barShows(mode, "tools");
  const undoEntry = useEditorStore(nextUndo);
  const redoEntry = useEditorStore(nextRedo);

  return (
    <div
      className="tool-rail"
      role="toolbar"
      aria-orientation="vertical"
      aria-label={t("chrome.rail.map_tools")}
    >
      <div className="tool-rail-group" role="group" aria-label={t("chrome.rail.tools")}>
        {TOOLS.filter(
          (entry) => (entry.id === "select" || brushes) && toolTakes(capabilities, entry.id),
        ).map((entry) => (
          <EditButton
            key={entry.id}
            sends={opens[entry.id]}
            className="icon"
            aria-pressed={tool === entry.id}
            aria-label={t(entry.label)}
            title={titled(t(entry.label), shortcutLabel(toolAction(entry.id)))}
            onClick={() => setTool(entry.id)}
          >
            {ICONS[entry.id]}
          </EditButton>
        ))}
      </div>
      {symmetryShown && (
        <div
          className="tool-rail-group tool-rail-symmetry"
          role="group"
          aria-label={t("chrome.symmetry.title")}
        >
          <SymmetryControl />
        </div>
      )}
      <div
        className="tool-rail-group tool-rail-foot"
        role="group"
        aria-label={t("chrome.rail.history")}
      >
        <button
          type="button"
          className="icon"
          disabled={!undoEntry}
          aria-label={t("chrome.edit.undo")}
          title={titled(
            undoEntry
              ? t("chrome.edit.undo_named", { edit: undoEntry.description })
              : t("chrome.edit.undo"),
            shortcutLabel("undo"),
          )}
          onClick={undo}
        >
          <RailGlyph>
            <path d="M5.5 3.5 2.5 6.5l3 3" />
            <path d="M2.5 6.5h7a4 4 0 0 1 0 8H7" />
          </RailGlyph>
        </button>
        <button
          type="button"
          className="icon"
          disabled={!redoEntry}
          aria-label={t("chrome.edit.redo")}
          title={titled(
            redoEntry
              ? t("chrome.edit.redo_named", { edit: redoEntry.description })
              : t("chrome.edit.redo"),
            shortcutLabel("redo"),
          )}
          onClick={redo}
        >
          <RailGlyph>
            <path d="m10.5 3.5 3 3-3 3" />
            <path d="M13.5 6.5h-7a4 4 0 0 0 0 8H9" />
          </RailGlyph>
        </button>
      </div>
    </div>
  );
}
