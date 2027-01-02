import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { HelpLink } from "../HelpLink";
import { QuestionDialog } from "../dialogs/QuestionDialog";

/** A save whose file something else wrote since it was opened, and the three ways on from it. */
export function ChangedOnDiskDialog() {
  const t = useT();
  const shown = useFileSessionStore((s) => s.changedOnDiskPrompt !== null);
  const answer = useFileSessionStore((s) => s.answerChangedOnDisk);
  if (!shown) return null;
  const title = t("overlays.changed_on_disk.title");

  return (
    <QuestionDialog
      title={title}
      aside={<HelpLink place="changedOnDisk" topic={title} />}
      onCancel={() => answer("cancel")}
      answers={[
        { label: t("overlays.changed_on_disk.save_as"), onPick: () => answer("save_as") },
        { label: t("overlays.changed_on_disk.overwrite"), onPick: () => answer("overwrite") },
      ]}
    >
      <p>{t("overlays.changed_on_disk.body")}</p>
    </QuestionDialog>
  );
}
