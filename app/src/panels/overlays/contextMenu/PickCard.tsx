import { useContext, useId, useRef, type ReactNode } from "react";
import type { PickSummary } from "../../../generated/PickSummary";
import { pickCard } from "../../../lib/addSystem";
import { usePlacedBeside } from "../usePlacedBeside";
import { useStarNamedSummary } from "../../useStarClassLabel";
import { PickNotes, PickWarnings } from "../../specialPicker/PickNotes";
import { MenuItem } from "./MenuItem";
import { useMapChromeStore } from "../../../store/mapChromeStore";
import { MenuSide } from "./menuState";

/** The space between a card and the menu it sits beside. */
const CARD_GAP_PX = 6;

/** What a pick's card says, under its title. */
export function PickCardBody({ title, summary }: { title: string; summary: PickSummary }) {
  const copy = pickCard(useStarNamedSummary(summary), title);
  return (
    <>
      <div className="map-tooltip-title">{title}</div>
      {copy.lines.map((line) => (
        <div key={line.label} className="map-tooltip-row">
          <span className="map-tooltip-label">{line.label}</span>
          <span className="map-tooltip-value">{line.text}</span>
        </div>
      ))}
      <PickWarnings card={copy} />
      <PickNotes card={copy} />
    </>
  );
}

/** A pick's card beside the menu that holds `row`, level with the row, on the side it opened on. */
function PickCard({
  row,
  title,
  summary,
}: {
  row: HTMLElement;
  title: string;
  summary: PickSummary;
}) {
  const side = useContext(MenuSide);
  const ref = useRef<HTMLDivElement>(null);
  const placed = usePlacedBeside(
    row,
    ref,
    () => ({
      rect: (row.closest(".context-menu") ?? row).getBoundingClientRect(),
      top: row.getBoundingClientRect().top,
    }),
    { overlap: -CARD_GAP_PX, prefer: side },
  );
  const style =
    placed === null
      ? { left: 0, top: 0, visibility: "hidden" as const }
      : { left: placed.left, top: placed.top };
  return (
    <div ref={ref} role="tooltip" className="map-tooltip pick-card" style={style}>
      <PickCardBody title={title} summary={summary} />
    </div>
  );
}

/**
 * A menu entry that shows its pick's card while it is the menu's active row: the pointer or the
 * focus came to it last. Without a summary yet, it is a plain entry.
 */
export function PickItem({
  run,
  className,
  title,
  hint,
  summary,
  children,
}: {
  run: () => unknown;
  className: string;
  title: string;
  hint?: string;
  summary?: PickSummary;
  children: ReactNode;
}) {
  const id = useId();
  const active = useMapChromeStore((s) => s.menuRow);
  const row = active?.card === id ? active.el : null;
  return (
    <div className="pick-item">
      <MenuItem card={id} run={run} className={className} hint={hint}>
        {children}
      </MenuItem>
      {row && summary && <PickCard row={row} title={title} summary={summary} />}
    </div>
  );
}
