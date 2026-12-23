import { useT } from "../../store/languageStore";
import { useProblemReportStore } from "../../store/problemReportStore";
import { useUnfamiliarSaveStore } from "../../store/unfamiliarSaveStore";
import { NoticeBar } from "./NoticeBar";

/** Says the open save has parts the editor doesn't know, until the player dismisses it. */
export function UnfamiliarSaveNotice() {
  const t = useT();
  const shown = useUnfamiliarSaveStore((s) => s.shown);
  const dismiss = useUnfamiliarSaveStore((s) => s.dismiss);
  const openReport = useProblemReportStore((s) => s.openReport);
  if (!shown) return null;

  return (
    <NoticeBar role="status" text={t("chrome.unfamiliar_save.text")}>
      <button type="button" onClick={() => void openReport()}>
        {t("chrome.report.open")}
      </button>
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.unfamiliar_save.dismiss")}
      </button>
    </NoticeBar>
  );
}
