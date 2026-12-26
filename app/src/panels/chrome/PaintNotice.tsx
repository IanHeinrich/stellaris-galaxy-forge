import { isPaintTarget } from "../../lib/documentKinds";
import { PAINT_NOTICE_WHY } from "../../lib/scenario/paintCopy";
import { useFileSessionStore, usePaintLayer } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { NoticeBar } from "./NoticeBar";
import { PaintModStatus } from "./PaintModStatus";

/** One row under the top bar for a scenario outside the mod, until the user says it is not for them. */
export function PaintNotice() {
  const t = useT();
  const ready = useFileSessionStore((s) => s.status === "ready");
  const target = useFileSessionStore((s) => isPaintTarget(s.kind));
  const saveIntoPaintMod = useFileSessionStore((s) => s.saveIntoPaintMod);
  const paint = usePaintLayer();
  const dismissed = usePaintModStore((s) => s.noticeDismissed);
  const dismissNotice = usePaintModStore((s) => s.dismissNotice);
  const dir = usePaintModStore((s) => s.paintMod?.scenarios_dir ?? null);
  if (!ready || !target || paint || dismissed) return null;

  return (
    <NoticeBar role="status" text={t(PAINT_NOTICE_WHY)} aside={<PaintModStatus />}>
      <button type="button" disabled={dir === null} onClick={() => void saveIntoPaintMod()}>
        {t("chrome.file.save_into_paint_mod")}
      </button>
      <button type="button" className="link" onClick={dismissNotice}>
        {t("chrome.paint_notice.not_for_me")}
      </button>
    </NoticeBar>
  );
}
