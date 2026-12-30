import type { MessageKey } from "../../lib/i18n";
import { shortcutLabel } from "../../lib/keys";
import { copiedLabel, movingLabel } from "../../lib/planetMove";
import { useT } from "../../store/app/languageStore";
import { useMapPlacementStore } from "../../store/pickers/mapPlacementStore";
import { richMessage } from "../richMessage";
import { useClipboard, useWaiting } from "../useCut";
import "./chrome.css";
import "../panels.css";

/**
 * What waits for a paste, at the top centre of the map in either view until it is pasted or
 * cancelled; on a narrow map it drops below the crumb. A copy stays after a paste. What
 * waits for a click to say where it goes takes its place meanwhile, and the bar says why a click
 * placed nothing.
 */
export function CutBar() {
  useT();
  const clipboard = useClipboard();
  const waiting = useWaiting();
  const centreClicked = useMapPlacementStore((s) => s.centreClicked);
  if (waiting !== null) {
    return centreClicked ? (
      <Bar line="chrome.cut_bar.centre_line" what={waiting.what} refused />
    ) : (
      <Bar line={waiting.line} what={waiting.what} />
    );
  }
  if (clipboard === null) return null;
  return clipboard.kind === "copy" ? (
    <Bar line="chrome.cut_bar.copy_line" what={copiedLabel(clipboard.planets)} />
  ) : (
    <Bar line="chrome.cut_bar.cut_line" what={movingLabel(clipboard.planets, clipboard.from)} />
  );
}

function Bar({
  line,
  what,
  refused = false,
}: {
  line: MessageKey;
  what: string;
  refused?: boolean;
}) {
  return (
    <div className="cut-bar-lane">
      <div className={refused ? "cut-bar pop-surface warn" : "cut-bar pop-surface"} role="status">
        {richMessage(line, {
          what: <b>{what}</b>,
          key: <kbd>{shortcutLabel("clearSelection")}</kbd>,
        })}
      </div>
    </div>
  );
}
