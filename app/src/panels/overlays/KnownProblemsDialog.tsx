import { groupCount, problemGroups } from "../../lib/knownProblems";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useT } from "../../store/app/languageStore";
import { Dialog } from "../Dialog";
import { dropRepeat } from "../keys";
import { ProblemLink } from "../ProblemLink";
import "./overlays.css";

/** The edits known to be broken for the open document, each with a link to its problem. */
export function KnownProblemsDialog() {
  const t = useT();
  const open = useKnownProblemsStore((s) => s.listOpen);
  const problems = useKnownProblemsStore((s) => s.problems);
  const close = useKnownProblemsStore((s) => s.closeList);
  if (!open || problems.length === 0) return null;
  const title = t("chrome.known_problems.list_title");

  return (
    <Dialog
      className="notice-dialog problems-dialog"
      scrim="launch over-window"
      label={title}
      onClose={close}
      onDismiss={close}
    >
      <h1>{title}</h1>
      {problemGroups(problems).map((group) => (
        <section key={`${group.level}/${group.version}`}>
          <p>{groupCount(group)}</p>
          <ul>
            {group.edits.map(({ title, issue }) => (
              <li key={`${title}/${issue}`}>
                <span>{title}</span>
                <ProblemLink title={title} issue={issue} />
              </li>
            ))}
          </ul>
        </section>
      ))}
      <div className="notice-actions" onKeyDown={dropRepeat}>
        <button type="button" autoFocus onClick={close}>
          {t("chrome.known_problems.ok")}
        </button>
      </div>
    </Dialog>
  );
}
