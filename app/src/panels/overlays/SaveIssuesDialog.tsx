import { msg } from "../../lib/i18n";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { Dialog } from "../Dialog";
import { HelpLink } from "../HelpLink";
import "./overlays.css";

/** What a save found wrong with the map, and the three ways on from it. */
export function SaveIssuesDialog() {
  const t = useT();
  const prompt = useFileSessionStore((s) => s.saveIssuesPrompt);
  const answer = useFileSessionStore((s) => s.answerSaveIssues);
  if (prompt === null) return null;
  const { count } = prompt;

  return (
    <Dialog
      className="notice-dialog"
      label={t("overlays.save_issues.title")}
      onClose={() => answer("cancel")}
      onDismiss={() => answer("cancel")}
    >
      <h1>
        {t("overlays.save_issues.title")}{" "}
        <HelpLink place="saving" topic={t("overlays.save_issues.help_topic")} />
      </h1>
      <p>{t("overlays.save_issues.body", { issues: msg("counts.issue", { n: count }) })}</p>
      <div className="notice-actions">
        <button type="button" autoFocus onClick={() => answer("review")}>
          {t("overlays.save_issues.view")}
        </button>
        <button type="button" onClick={() => answer("save")}>
          {t("overlays.save_issues.save")}
        </button>
        <button type="button" onClick={() => answer("cancel")}>
          {t("overlays.save_issues.cancel")}
        </button>
      </div>
    </Dialog>
  );
}
