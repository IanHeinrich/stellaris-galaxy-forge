import { shortcutLabel } from "../../lib/keys";
import { copiedLabel, movingLabel } from "../../lib/planetMove";
import { useT } from "../../store/app/languageStore";
import { richMessage } from "../richMessage";
import { useClipboard } from "../useCut";
import "./chrome.css";
import "../panels.css";

/**
 * What waits for a paste, at the top centre of the map in either view until it is pasted or
 * cancelled; on a narrow map it drops below the crumb. A copy stays after a paste.
 */
export function CutBar() {
  useT();
  const clipboard = useClipboard();
  if (clipboard === null) return null;
  const copy = clipboard.kind === "copy";
  return (
    <div className="cut-bar-lane">
      <div className="cut-bar pop-surface" role="status">
        {richMessage(copy ? "chrome.cut_bar.copy_line" : "chrome.cut_bar.cut_line", {
          what: (
            <b>
              {copy
                ? copiedLabel(clipboard.planets)
                : movingLabel(clipboard.planets, clipboard.from)}
            </b>
          ),
          key: <kbd>{shortcutLabel("clearSelection")}</kbd>,
        })}
      </div>
    </div>
  );
}
