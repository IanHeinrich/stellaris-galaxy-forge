import type { LiHTMLAttributes } from "react";
import type { HistoryEntry } from "../generated/HistoryEntry";
import { messageText } from "../lib/i18n";
import { useT } from "../store/app/languageStore";
import { ENTER, SPACE } from "./keys";

/** One line of the list: a change by its number, and what a click on it does, if anything. */
export interface Change extends HistoryEntry {
  mark?: "current" | "undone";
  title?: string;
  onPick?: () => void;
}

/** Changes as numbered lines, in the order given. */
export function ChangeList({ changes }: { changes: readonly Change[] }) {
  useT();
  return (
    <ul className="change-list">
      {changes.map(({ seq, description, mark, title, onPick }) => (
        <li key={seq} className={mark} title={title} {...(onPick && pickable(onPick))}>
          <span className="muted">#{seq}</span>
          <span className="change-label">{messageText(description)}</span>
        </li>
      ))}
    </ul>
  );
}

function pickable(onPick: () => void): LiHTMLAttributes<HTMLLIElement> {
  return {
    role: "button",
    tabIndex: 0,
    onClick: onPick,
    onKeyDown: (e) => {
      if (e.key !== ENTER && e.key !== SPACE) return;
      e.preventDefault();
      onPick();
    },
  };
}
