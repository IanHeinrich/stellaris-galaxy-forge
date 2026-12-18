import { isPaintTarget } from "../../lib/documentKinds";
import { PAINT_NOTICE_WHY } from "../../lib/paintCopy";
import { useFileSessionStore, usePaintLayer } from "../../store/fileSessionStore";
import { useT } from "../../store/languageStore";
import { usePaintModStore } from "../../store/paintModStore";
import "./chrome.css";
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
    <div className="paint-notice" role="status">
      <span>{t(PAINT_NOTICE_WHY)}</span>
      <PaintModStatus />
      <span className="spacer" />
      <button type="button" disabled={dir === null} onClick={() => void saveIntoPaintMod()}>
        {t("chrome.file.save_into_paint_mod")}
      </button>
      <button type="button" className="link" onClick={dismissNotice}>
        {t("chrome.paint_notice.not_for_me")}
      </button>
    </div>
  );
}
