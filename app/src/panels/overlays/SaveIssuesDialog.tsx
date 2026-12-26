import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { HelpLink } from "../HelpLink";
import { QuestionDialog } from "../dialogs/QuestionDialog";

/** What a save found wrong with the map, and the three ways on from it. */
export function SaveIssuesDialog() {
  const t = useT();
  const prompt = useFileSessionStore((s) => s.saveIssuesPrompt);
  const answer = useFileSessionStore((s) => s.answerSaveIssues);
  if (prompt === null) return null;
  const { count, issues } = prompt;

  return (
    <QuestionDialog
      title={t("overlays.save_issues.title")}
      aside={<HelpLink place="saving" topic={t("overlays.save_issues.help_topic")} />}
      onCancel={() => answer("cancel")}
      answers={[
        { label: t("overlays.save_issues.view"), onPick: () => answer("review") },
        { label: t("overlays.save_issues.save"), onPick: () => answer("save") },
      ]}
    >
      <p>{t("overlays.save_issues.body", { n: count })}</p>
      <p className="question-lines">{issues}</p>
    </QuestionDialog>
  );
}
