import type { KeyboardEvent } from "react";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { Dialog } from "../Dialog";
import { ENTER, SPACE } from "../keys";
import "./overlays.css";

/** Stops a key held since before the dialog opened from pressing the button that takes focus. */
function dropRepeat(e: KeyboardEvent) {
  if (e.repeat && (e.key === ENTER || e.key === SPACE)) e.preventDefault();
}

/** What a save or a restore asks before it writes, and the choice to go on or cancel. */
export function SaveAnywayDialog() {
  const t = useT();
  const prompt = useFileSessionStore((s) => s.saveAnywayPrompt);
  const answer = useFileSessionStore((s) => s.answerSaveAnyway);
  if (prompt === null) return null;
  const { title, question, more = [], args, ok, focus } = prompt;

  return (
    <Dialog
      className="notice-dialog"
      scrim="launch over-window"
      label={t(title, args)}
      onClose={() => answer(false)}
      onDismiss={() => answer(false)}
    >
      <h1>{t(title, args)}</h1>
      <p className="notice-lines">{[question, ...more].map((key) => t(key, args)).join("\n\n")}</p>
      <div className="notice-actions" onKeyDown={dropRepeat}>
        <button type="button" autoFocus={focus === "ok"} onClick={() => answer(true)}>
          {t(ok)}
        </button>
        <button type="button" autoFocus={focus === "cancel"} onClick={() => answer(false)}>
          {t("status.save_anyway.cancel")}
        </button>
      </div>
    </Dialog>
  );
}
