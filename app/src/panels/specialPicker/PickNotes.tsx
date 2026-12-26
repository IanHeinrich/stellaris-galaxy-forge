import type { ReactNode } from "react";
import type { pickCard } from "../../lib/addSystem";
import "./specialPicker.css";

/** One labelled line of a pick's detail pane. */
export function BrowseFact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="browse-fact">
      <span className="k">{label}</span>
      <span>{children}</span>
    </div>
  );
}

/** What a pick's card says under its lines: whether there can be another, and what is left out. */
export function PickNotes({ card }: { card: Omit<ReturnType<typeof pickCard>, "lines"> }) {
  return (
    <>
      {card.unique && (
        <div className={card.unique.warn ? "pick-note warn" : "pick-note muted"}>
          {card.unique.text}
        </div>
      )}
      {card.clusterSystems && <div className="pick-note muted">{card.clusterSystems}</div>}
      {card.storyKept && <div className="pick-note warn">{card.storyKept}</div>}
      {card.missingDlc && <div className="pick-note muted">{card.missingDlc}</div>}
    </>
  );
}
