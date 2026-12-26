import { useT } from "../../store/app/languageStore";
import { documentCapabilities } from "../../lib/capabilities";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useBugReportStore } from "../../store/app/bugReportStore";
import { useDamagedSaveShown } from "../../store/file/damagedSaveStore";
import { useUnfamiliarSaveStore } from "../../store/file/unfamiliarSaveStore";
import { NoticeBar } from "./NoticeBar";

/**
 * Says the open save has parts the editor doesn't know, or is too old for all of its pages, until
 * the player dismisses it. A damaged save is told of first: that notice names what is wrong, and the
 * damage can be what the editor doesn't know.
 */
export function UnfamiliarSaveNotice() {
  const t = useT();
  const { colonies } = useFileSessionStore(documentCapabilities);
  const shown = useUnfamiliarSaveStore((s) => s.shown);
  const dismiss = useUnfamiliarSaveStore((s) => s.dismiss);
  const openReport = useBugReportStore((s) => s.openReport);
  const damaged = useDamagedSaveShown();
  if (!shown || damaged) return null;

  return (
    <NoticeBar
      role="status"
      text={t(colonies ? "chrome.unfamiliar_save.text" : "chrome.unfamiliar_save.before_4_0")}
    >
      <button type="button" onClick={() => void openReport()}>
        {t("chrome.report.open")}
      </button>
      <button type="button" className="link" onClick={dismiss}>
        {t("chrome.unfamiliar_save.dismiss")}
      </button>
    </NoticeBar>
  );
}
