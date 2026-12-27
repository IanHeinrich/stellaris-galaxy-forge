import type { MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { copiedLabel, movingLabel } from "../../lib/planetMove";
import { useT } from "../../store/app/languageStore";
import { richMessage } from "../richMessage";
import { useClipboard, useWaitingName } from "../useCut";
import "./chrome.css";
import "../panels.css";

/**
 * What waits for a paste, at the top centre of the map in either view until it is pasted or
 * cancelled; on a narrow map it drops below the crumb. A copy stays after a paste. A planet that
 * waits for a click to say where it goes takes its place meanwhile.
 */
export function CutBar() {
  useT();
  const clipboard = useClipboard();
  const waiting = useWaitingName();
  if (waiting !== null) return <Bar line="chrome.cut_bar.place_line" what={waiting} />;
  if (clipboard === null) return null;
  return clipboard.kind === "copy" ? (
    <Bar line="chrome.cut_bar.copy_line" what={copiedLabel(clipboard.planets)} />
  ) : (
    <Bar line="chrome.cut_bar.cut_line" what={movingLabel(clipboard.planets, clipboard.from)} />
  );
}

function Bar({ line, what }: { line: MessageKey; what: string }) {
  return (
    <div className="cut-bar-lane">
      <div className="cut-bar pop-surface" role="status">
        {richMessage(line, {
          what: <b>{what}</b>,
          key: <kbd>{shortcutLabel("clearSelection")}</kbd>,
        })}
      </div>
    </div>
  );
}
