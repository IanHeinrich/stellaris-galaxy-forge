import { useT } from "../../store/app/languageStore";
import { useBugReportStore } from "../../store/app/bugReportStore";
import { NoticeBar } from "./NoticeBar";

/** Says the previous run crashed, whether or not a document is open, until the player answers. */
export function CrashNotice() {
  const t = useT();
  const shown = useBugReportStore((s) => s.crashedLastTime);
  const openReport = useBugReportStore((s) => s.openReport);
  const dismiss = useBugReportStore((s) => s.dismissCrashedLastTime);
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
