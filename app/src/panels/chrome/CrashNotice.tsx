import { useT } from "../../store/languageStore";
import { useProblemReportStore } from "../../store/problemReportStore";
import { NoticeBar } from "./NoticeBar";

/** Says the previous run crashed, whether or not a document is open, until the player answers. */
export function CrashNotice() {
  const t = useT();
  const shown = useProblemReportStore((s) => s.crashedLastTime);
  const openReport = useProblemReportStore((s) => s.openReport);
  const dismiss = useProblemReportStore((s) => s.dismissCrashedLastTime);
  if (!shown) return null;

  return (
    <NoticeBar role="status" text={t("chrome.crash.last_time")}>
      <button type="button" onClick={() => void openReport()}>
        {t("chrome.report.open")}
      </button>
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.crash.dismiss")}
      </button>
    </NoticeBar>
  );
}
