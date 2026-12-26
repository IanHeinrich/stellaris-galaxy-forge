import { messageText } from "../../lib/i18n";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useT } from "../../store/app/languageStore";
import { Dialog } from "../Dialog";
import { dropRepeat } from "../keys";
import { ProblemLink } from "../ProblemLink";
import "./overlays.css";

/** Why the edit just tried was refused, or the warning about the one just made. */
export function KnownProblemDialog() {
  const t = useT();
  const problem = useKnownProblemsStore((s) => s.told);
  const close = useKnownProblemsStore((s) => s.closeTold);
  if (problem === null) return null;
  const { title, issue, message } = problem;

  return (
    <Dialog
      className="notice-dialog"
      scrim="launch over-window"
      label={title}
      onClose={close}
      onDismiss={close}
    >
      <h1>{title}</h1>
      <p className="notice-lines">{messageText(message)}</p>
      <div className="notice-actions" onKeyDown={dropRepeat}>
        <ProblemLink title={title} issue={issue} />
        <button type="button" autoFocus onClick={close}>
          {t("chrome.known_problems.ok")}
        </button>
      </div>
    </Dialog>
  );
}
