import type { HistoryEntry } from "../../generated/HistoryEntry";
import { nextUndo, useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { ChangeList, type Change } from "../ChangeList";
import "./browser.css";

/** The change log: applied ops oldest first, then the undone ones greyed; clicking jumps there. */
export function HistoryPanel() {
  const t = useT();
  const status = useFileSessionStore((s) => s.status);
  const history = useEditorStore((s) => s.history);
  const undoTo = useEditorStore((s) => s.undoTo);
  const redoTo = useEditorStore((s) => s.redoTo);
  const current = useEditorStore(nextUndo);

  if (status !== "ready") return null;
  const change = (entry: HistoryEntry, applied: boolean): Change => ({
    ...entry,
    mark: applied ? (entry === current ? "current" : undefined) : "undone",
    title: t(applied ? "browser.history.undo_back" : "browser.history.redo_forward", {
      description: entry.description,
      seq: String(entry.seq),
    }),
    onPick: () => void (applied ? undoTo(entry.seq) : redoTo(entry.seq)),
  });
  const changes = [
    ...history.undo.map((entry) => change(entry, true)),
    ...history.redo.map((entry) => change(entry, false)),
  ];
  return (
    <div className="history">
      <h3>{t("browser.history.title")}</h3>
      {changes.length === 0 ? (
        <div className="muted">{t("browser.history.none")}</div>
      ) : (
        <ChangeList changes={changes} />
      )}
    </div>
  );
}
