import {
  PAINT_MOD_NOT_INSTALLED_LINE,
  PAINT_MOD_NOT_INSTALLED_LINK,
  paintModStatusCopy,
} from "../../lib/scenario/paintCopy";
import { useT } from "../../store/app/languageStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import "./chrome.css";
import { openPaintWorkshop } from "../paintMod";
import { richMessage } from "../richMessage";

/** The mod on this machine, in one line: what to do next, or that nothing is needed. */
export function PaintModStatus() {
  const t = useT();
  const known = usePaintModStore((s) => s.known);
  const paintMod = usePaintModStore((s) => s.paintMod);
  if (!known) return null;
  const status = paintModStatusCopy(paintMod);
  const className = status.warn ? "paint-mod-status warn" : "paint-mod-status";
  if (status.action === "subscribe") {
    return (
      <span className={className}>
        {richMessage(PAINT_MOD_NOT_INSTALLED_LINE, {
          link: (
            <button type="button" className="link" onClick={openPaintWorkshop}>
              {t(PAINT_MOD_NOT_INSTALLED_LINK)}
            </button>
          ),
        })}
      </span>
    );
  }
  return <span className={className}>{t(status.headline)}</span>;
}
