import { messageText } from "../../lib/i18n";
import { useKnownProblemsStore } from "../../store/file/knownProblemsStore";
import { useT } from "../../store/app/languageStore";
import { ProblemLink } from "../ProblemLink";
import { QuestionDialog, QuestionText } from "../dialogs/QuestionDialog";

/** Why the edit just tried was refused, or the warning about the one just made. */
export function KnownProblemDialog() {
  const t = useT();
  const problem = useKnownProblemsStore((s) => s.told);
  const close = useKnownProblemsStore((s) => s.closeTold);
  if (problem === null) return null;
  const { title, issue, message } = problem;

  return (
    <QuestionDialog
      title={title}
      cancel={null}
      onCancel={close}
      answers={[{ label: t("chrome.known_problems.ok"), onPick: close }]}
      focus="last"
      extra={<ProblemLink title={title} issue={issue} />}
    >
      <QuestionText text={[messageText(message)]} />
    </QuestionDialog>
  );
}
