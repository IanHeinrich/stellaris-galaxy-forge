import { useDamagedSaveShown, useDamagedSaveStore } from "../../store/file/damagedSaveStore";
import { useT } from "../../store/app/languageStore";
import { showIssues } from "../../store/issuesStore";
import { NoticeBar } from "./NoticeBar";

/** Says part of the open save is damaged, until the player dismisses it. */
export function DamagedSaveNotice() {
  const t = useT();
  const shown = useDamagedSaveShown();
  const dismiss = useDamagedSaveStore((s) => s.dismiss);
  if (!shown) return null;

  return (
    <NoticeBar role="status" text={t("chrome.damaged_save.text")}>
      <button type="button" onClick={() => showIssues("baseline", "entry_skipped")}>
        {t("chrome.damaged_save.view")}
      </button>
      <button type="button" onClick={dismiss}>
        {t("chrome.damaged_save.dismiss")}
      </button>
    </NoticeBar>
  );
}
