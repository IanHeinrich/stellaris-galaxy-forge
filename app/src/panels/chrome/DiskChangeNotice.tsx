import { diskChangeLine } from "../../lib/documentKinds";
import type { DocumentKind } from "../../generated/DocumentKind";
import { t } from "../../lib/i18n";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { diskChangeShown } from "../../store/fileSessionStore.refresh";
import "./chrome.css";

/** What the banner says about the file, and what Reload costs, before the buttons. */
function diskChangeText(kind: DocumentKind | null, path: string | null, dirty: boolean): string {
  const what = diskChangeLine(kind, path);
  return dirty ? t("chrome.disk_change.drops_edits", { what }) : what;
}

/** One row under the top bar while the open file has changed on disk and the user hasn't said what to do. */
export function DiskChangeNotice() {
  const t = useT();
  const shown = useFileSessionStore(diskChangeShown);
  const kind = useFileSessionStore((s) => s.kind);
  const path = useFileSessionStore((s) => s.path);
  const dirty = useFileSessionStore((s) => s.dirty);
  const answer = useFileSessionStore((s) => s.answerDiskChange);
  if (shown !== "banner") return null;

  return (
    <div className="paint-notice disk-change-notice" role="alert">
      <span>{diskChangeText(kind, path, dirty)}</span>
      <span className="spacer" />
      <button type="button" onClick={() => void answer("reload")}>
        {t("chrome.disk_change.reload")}
      </button>
      <button type="button" className="link" onClick={() => void answer("keep")}>
        {t(dirty ? "chrome.disk_change.keep_changes" : "chrome.disk_change.not_now")}
      </button>
    </div>
  );
}
