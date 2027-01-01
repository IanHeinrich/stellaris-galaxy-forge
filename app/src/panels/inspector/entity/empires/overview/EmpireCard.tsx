import type { ReactNode } from "react";
import { useT } from "../../../../../store/app/languageStore";
import { Glyph } from "../../../../Glyph";
import { DrillRow } from "../../../parts";

/**
 * What a card's or a row's end says: how many there are, then whether it opens a window or the
 * panel. It is in the colour of an editable field where the part `edits`.
 */
function Opens({
  count,
  window = false,
  edits = true,
}: {
  count?: string;
  window?: boolean;
  edits?: boolean;
}) {
  return (
    <span className={edits ? "empire-opens edits" : "empire-opens"}>
      {count}
      {window ? (
        <Glyph className="empire-window" size={13}>
          <path d="M5.5 10.5h-3v-8h8v3" />
          <rect x="5.5" y="5.5" width="8" height="8" />
        </Glyph>
      ) : (
        <span aria-hidden="true">›</span>
      )}
    </span>
  );
}

/** A part of an empire as a card that opens it, in the panel or in a `window` of its own. */
export function EmpireCard({
  title,
  count,
  window = false,
  onOpen,
  children,
}: {
  title: string;
  count?: string;
  window?: boolean;
  onOpen: () => void;
  children: ReactNode;
}) {
  return (
    <DrillRow className="empire-card" onOpen={onOpen}>
      <div className="empire-card-head">
        <span className="empire-card-title">{title}</span>
        <Opens count={count} window={window} />
      </div>
      {children}
    </DrillRow>
  );
}

/** A part of an empire as a line that opens it in the panel. */
export function EmpireRow({
  title,
  tail,
  edits,
  onOpen,
}: {
  title: string;
  tail?: string;
  /** Whether anything in it can be changed. */
  edits: boolean;
  onOpen: () => void;
}) {
  return (
    <DrillRow className="empire-row" onOpen={onOpen}>
      <span>{title}</span>
      <Opens count={tail} edits={edits} />
    </DrillRow>
  );
}

/** What a card says of a part the empire has nothing in. */
export function NoneHeld() {
  return <div className="muted">{useT()("entity.overview.none")}</div>;
}

/** The pictures of what an empire has, and how many more there are. */
export function CardArt({
  className,
  more = 0,
  children,
}: {
  className: string;
  more?: number;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <div className={`empire-card-art ${className}`}>
      {children}
      {more > 0 && (
        <span className="muted">{t("entity.overview.more", { count: String(more) })}</span>
      )}
    </div>
  );
}
