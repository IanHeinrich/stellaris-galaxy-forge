import { useT } from "../../store/languageStore";
import { useProblemReportStore } from "../../store/problemReportStore";
import { Dialog } from "../Dialog";
import { dropRepeat } from "../keys";
import "./overlays.css";

/** Says something in the app crashed and the app goes on, and whether the last change may be cut short. */
export function CrashDialog() {
  const t = useT();
  const crash = useProblemReportStore((s) => s.crash);
  const openReport = useProblemReportStore((s) => s.openReport);
  const close = useProblemReportStore((s) => s.closeCrash);
  if (crash === null) return null;
  const title = t("chrome.crash.title");

  return (
    <Dialog
      className="notice-dialog"
      scrim="launch over-window"
      label={title}
      onClose={close}
      onDismiss={close}
    >
      <h1>{title}</h1>
      <p>{t("chrome.crash.keep_working")}</p>
      {crash.editIncomplete && <p className="warn">{t("chrome.crash.incomplete")}</p>}
      <div className="notice-actions" onKeyDown={dropRepeat}>
        <button type="button" onClick={() => void openReport()}>
          {t("chrome.report.open")}
        </button>
        <button type="button" autoFocus onClick={close}>
          {t("chrome.crash.close")}
        </button>
      </div>
    </Dialog>
  );
}
