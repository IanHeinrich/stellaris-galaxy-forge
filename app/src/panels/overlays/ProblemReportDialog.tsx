import { useT } from "../../store/languageStore";
import { useProblemReportStore } from "../../store/problemReportStore";
import { Dialog } from "../Dialog";
import { dropRepeat } from "../keys";
import "./overlays.css";

/** The problem report as it is copied, and where a player can take it. */
export function ProblemReportDialog() {
  const t = useT();
  const open = useProblemReportStore((s) => s.open);
  const report = useProblemReportStore((s) => s.report);
  const error = useProblemReportStore((s) => s.error);
  const copied = useProblemReportStore((s) => s.copied);
  const copy = useProblemReportStore((s) => s.copy);
  const openLogFolder = useProblemReportStore((s) => s.openLogFolder);
  const openBugReports = useProblemReportStore((s) => s.openBugReports);
  const openNewIssue = useProblemReportStore((s) => s.openNewIssue);
  const close = useProblemReportStore((s) => s.closeReport);
  if (!open) return null;
  const title = t("chrome.report.open");

  return (
    <Dialog
      className="notice-dialog report-dialog"
      scrim="launch over-window"
      label={title}
      onClose={close}
      onDismiss={close}
    >
      <h1>{title}</h1>
      <p>{t("chrome.report.nothing_sent")}</p>
      <textarea
        readOnly
        aria-label={t("chrome.report.text")}
        placeholder={error === null ? t("chrome.report.reading") : undefined}
        value={report ?? ""}
      />
      {error !== null && <p className="warn">{error}</p>}
      <div className="notice-actions" onKeyDown={dropRepeat}>
        <button type="button" className="link" onClick={() => void openNewIssue()}>
          {t("chrome.report.github")}
        </button>
        <button type="button" className="primary" onClick={() => void openBugReports()}>
          {t("chrome.report.steam")}
        </button>
        <button type="button" disabled={report === null} onClick={() => void copy()}>
          {t(copied ? "chrome.report.copied" : "chrome.report.copy")}
        </button>
        <button type="button" onClick={() => void openLogFolder()}>
          {t("chrome.report.log_folder")}
        </button>
        <button type="button" onClick={close}>
          {t("chrome.report.close")}
        </button>
      </div>
    </Dialog>
  );
}
