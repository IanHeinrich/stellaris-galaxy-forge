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

type Notes = Omit<ReturnType<typeof pickCard>, "lines">;

/** What a pick's card warns of: that the galaxy has it, or its event chain, already. */
export function PickWarnings({ card: { unique, storyKept } }: { card: Notes }) {
  return (
    <>
      {unique?.warn && <div className="pick-note warn">{unique.text}</div>}
      {storyKept && <div className="pick-note warn">{storyKept}</div>}
    </>
  );
}

/** What a pick's card says under its lines: whether there can be another, and what is left out. */
export function PickNotes({ card: { unique, clusterSystems, missingDlc } }: { card: Notes }) {
  return (
    <>
      {unique && !unique.warn && <div className="pick-note muted">{unique.text}</div>}
      {clusterSystems && <div className="pick-note muted">{clusterSystems}</div>}
      {missingDlc && <div className="pick-note muted">{missingDlc}</div>}
    </>
  );
}
