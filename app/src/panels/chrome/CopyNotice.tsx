import { replacedAt } from "../../lib/backups";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { restoreCopy } from "../../store/file/fileSessionStore.restore";
import { savesHeld } from "../../store/file/fileSessionStore.saveGate";
import { useT } from "../../store/app/languageStore";
import { NoticeBar } from "./NoticeBar";

/** What the open document is while it is a copy of a backup. */
export function CopyNotice() {
  const t = useT();
  const copy = useFileSessionStore((s) => s.copy);
  const dirty = useFileSessionStore((s) => s.dirty);
  const writing = useFileSessionStore((s) => s.saving || savesHeld(s));
  const close = useFileSessionStore((s) => s.close);
  if (copy === null) return null;

  return (
    <NoticeBar role="status" text={t("chrome.copy.what", { when: replacedAt(copy.backup) })}>
      {!dirty && (
        <button type="button" disabled={writing} onClick={() => void restoreCopy()}>
          {t("chrome.copy.restore")}
        </button>
      )}
      <button type="button" className="link" disabled={writing} onClick={() => void close()}>
        {t("chrome.copy.close")}
      </button>
    </NoticeBar>
  );
}
