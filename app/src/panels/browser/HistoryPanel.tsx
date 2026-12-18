import type { HistoryEntry } from "../../generated/HistoryEntry";
import { messageText } from "../../lib/i18n";
import { nextUndo, useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { ENTER, SPACE } from "../keys";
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
  const row = (entry: HistoryEntry, applied: boolean) => {
    const description = messageText(entry.description);
    const go = () => void (applied ? undoTo(entry.seq) : redoTo(entry.seq));
    return (
      <li
        key={entry.seq}
        role="button"
        tabIndex={0}
        className={applied ? (entry === current ? "current" : undefined) : "undone"}
        title={t(applied ? "browser.history.undo_back" : "browser.history.redo_forward", {
          description: entry.description,
          seq: String(entry.seq),
        })}
        onClick={go}
        onKeyDown={(e) => {
          if (e.key !== ENTER && e.key !== SPACE) return;
          e.preventDefault();
          go();
        }}
      >
        <span className="muted">#{entry.seq}</span>
        <span className="history-label">{description}</span>
      </li>
    );
  };
  return (
    <div className="history">
      <h3>{t("browser.history.title")}</h3>
      {history.undo.length === 0 && history.redo.length === 0 ? (
        <div className="muted">{t("browser.history.none")}</div>
      ) : (
        <ul className="history-list">
          {history.undo.map((entry) => row(entry, true))}
          {history.redo.map((entry) => row(entry, false))}
        </ul>
      )}
    </div>
  );
}
