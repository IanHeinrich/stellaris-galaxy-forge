import { groupCount, problemGroups } from "../../lib/knownProblems";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useT } from "../../store/app/languageStore";
import { ProblemLink } from "../ProblemLink";
import { QuestionDialog } from "../dialogs/QuestionDialog";

/** The edits known to be broken for the open document, each with a link to its problem. */
export function KnownProblemsDialog() {
  const t = useT();
  const open = useKnownProblemsStore((s) => s.listOpen);
  const problems = useKnownProblemsStore((s) => s.problems);
  const close = useKnownProblemsStore((s) => s.closeList);
  if (!open || problems.length === 0) return null;

  return (
    <QuestionDialog
      title={t("chrome.known_problems.list_title")}
      cancel={null}
      onCancel={close}
      answers={[{ label: t("chrome.known_problems.ok"), onPick: close }]}
      focus="last"
    >
      {problemGroups(problems).map((group) => (
        <section key={`${group.level}/${group.version}`} className="problem-group">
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
    </QuestionDialog>
  );
}
