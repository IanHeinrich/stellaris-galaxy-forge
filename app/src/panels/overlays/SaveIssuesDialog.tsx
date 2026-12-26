import { useFileSessionStore } from "../../store/fileSessionStore";
import { issueGroups, issueRowText } from "../../store/browserRows";
import { LISTED, moreThanListed } from "../../store/file/fileSessionStore.saveGate";
import { systemNameOf, useGalaxyStore } from "../../store/galaxyStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useT } from "../../store/app/languageStore";
import { HelpLink } from "../HelpLink";
import { QuestionDialog, QuestionText } from "../dialogs/QuestionDialog";

/** What a save found wrong with the map, the first of it as the Issues tab lists it, and the three ways on. */
export function SaveIssuesDialog() {
  const t = useT();
  const prompt = useFileSessionStore((s) => s.saveIssuesPrompt);
  const answer = useFileSessionStore((s) => s.answerSaveIssues);
  const systems = useGalaxyStore((s) => s.systems);
  const names = useGameDataStore((s) => s.names);
  if (prompt === null) return null;
  const { count, issues } = prompt;
  const groups = issueGroups(issues, (id) => systemNameOf(systems, names, id));
  const listed = groups
    .flatMap(({ code, rows }) => rows.map((row) => ({ code, row })))
    .slice(0, LISTED);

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
      {groups.map(({ code, title }) => {
        const rows = listed.filter((entry) => entry.code === code);
        if (rows.length === 0) return null;
        return (
          <div key={code} className="save-issues">
            <strong>{title}</strong>
            {rows.map(({ row }, i) => {
              const { name, detail } = issueRowText(row);
              return (
                <p key={i}>
                  {name}
                  {detail !== undefined && <span>{detail}</span>}
                </p>
              );
            })}
          </div>
        );
      })}
      <QuestionText text={moreThanListed(count)} />
    </QuestionDialog>
  );
}
