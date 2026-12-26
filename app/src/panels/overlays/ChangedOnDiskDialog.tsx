import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { Dialog } from "../Dialog";
import { HelpLink } from "../HelpLink";
import "./overlays.css";

/** A save whose file something else wrote since it was opened, and the three ways on from it. */
export function ChangedOnDiskDialog() {
  const t = useT();
  const shown = useFileSessionStore((s) => s.changedOnDiskPrompt !== null);
  const answer = useFileSessionStore((s) => s.answerChangedOnDisk);
  if (!shown) return null;

  return (
    <Dialog
      className="notice-dialog"
      scrim="launch over-window"
      label={t("overlays.changed_on_disk.title")}
      onClose={() => answer("cancel")}
      onDismiss={() => answer("cancel")}
    >
      <h1>
        {t("overlays.changed_on_disk.title")}{" "}
        <HelpLink place="changedOnDisk" topic={t("overlays.changed_on_disk.title")} />
      </h1>
      <p>{t("overlays.changed_on_disk.body")}</p>
      <div className="notice-actions">
        <button type="button" autoFocus onClick={() => answer("save_as")}>
          {t("overlays.changed_on_disk.save_as")}
        </button>
        <button type="button" onClick={() => answer("overwrite")}>
          {t("overlays.changed_on_disk.overwrite")}
        </button>
        <button type="button" onClick={() => answer("cancel")}>
          {t("overlays.changed_on_disk.cancel")}
        </button>
      </div>
    </Dialog>
  );
}
