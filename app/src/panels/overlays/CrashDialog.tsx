import { useT } from "../../store/app/languageStore";
import { useBugReportStore } from "../../store/app/bugReportStore";
import { QuestionDialog } from "../dialogs/QuestionDialog";

/** Says something in the app crashed and the app goes on, and whether the last change may be cut short. */
export function CrashDialog() {
  const t = useT();
  const crash = useBugReportStore((s) => s.crash);
  const openReport = useBugReportStore((s) => s.openReport);
  const close = useBugReportStore((s) => s.closeCrash);
  if (crash === null) return null;

  return (
    <QuestionDialog
      title={t("chrome.crash.title")}
      cancel={t("chrome.crash.close")}
      onCancel={close}
      answers={[{ label: t("chrome.report.open"), onPick: () => void openReport() }]}
    >
      <p>{t("chrome.crash.keep_working")}</p>
      {crash.editIncomplete && <p className="warn">{t("chrome.crash.incomplete")}</p>}
    </QuestionDialog>
  );
}
