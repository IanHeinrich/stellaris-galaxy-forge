import type { ReactNode } from "react";
import { Icon } from "../parts";
import { useTextureFailed } from "../useTextureUrl";

/** The art and the lines of a head drawn as a card, across the width of the pane. */
export interface HeadCard {
  /** The texture key of the art behind the card. */
  backdrop?: string | null;
  /** Whoever the page is about, at the card's left. Its room is given up only where the picture is missing. */
  portrait?: {
    /** Its texture key. */
    art: string;
    /** What it says on hover. */
    title?: string;
  };
  /** Drawn down the card's left edge. */
  mark?: ReactNode;
  /** What stands under the name. */
  lines?: ReactNode;
}

/**
 * What heads every page: what the page is about by name and id, any `badges` after them, and
 * `action` at the end of the line. With a `card` it is a card with the game's art; without one, a
 * plain line with `sub` under it, beside a `picture` where the page has a large one.
 */
export function PageHead({
  name,
  field,
  id,
  icon,
  badges,
  action,
  sub,
  card,
  picture,
  className,
}: {
  name: ReactNode;
  /** The field that edits the name, in its place. */
  field?: ReactNode;
  /** A number is an entity's id; a text stands as it is. */
  id?: number | string | null;
  icon?: ReactNode;
  badges?: ReactNode;
  action?: ReactNode;
  sub?: ReactNode;
  card?: HeadCard;
  /** The picture at the left of the line and `sub`, and what stands under them. */
  picture?: { art: ReactNode; foot?: ReactNode };
  /** How the icon stands on the line, where it isn't one of the text's height. */
  className?: string;
}) {
  const line = (
    <div className={className === undefined ? "ins-head" : `ins-head ${className}`}>
      {icon}
      {field ?? <span className="name">{name}</span>}
      {id != null && <span className="muted mono">{typeof id === "number" ? `#${id}` : id}</span>}
      {badges}
      {action}
    </div>
  );
  if (card !== undefined) return <Card card={card}>{line}</Card>;
  const lines = (
    <>
      {line}
      {sub !== undefined && <div className="ins-sub muted">{sub}</div>}
    </>
  );
  if (picture === undefined) return lines;
  return (
    <div className="ins-head-pictured">
      {picture.art}
      <div>
        {lines}
        {picture.foot}
      </div>
    </div>
  );
}

function Card({
  card: { backdrop, portrait, mark, lines },
  children,
}: {
  card: HeadCard;
  children: ReactNode;
}) {
  const missing = useTextureFailed(portrait?.art ?? "");
  const pictured = portrait !== undefined && !missing;
  return (
    <div className={`page-head${backdrop == null ? "" : " art"}${pictured ? " pictured" : ""}`}>
      {backdrop != null && <Icon className="page-head-art" keys={[backdrop]} />}
      {pictured && (
        <Icon
          key={portrait.art}
          className="page-head-portrait"
          keys={[portrait.art]}
          title={portrait.title}
        />
      )}
      {children}
      {lines !== undefined && <div className="page-head-lines">{lines}</div>}
      {mark}
    </div>
  );
}

/** The button at the end of a head that clears what the page shows; `title` says so. */
export function HeadClose({
  title,
  onClose,
  children = "×",
}: {
  title: string;
  onClose: () => void;
  children?: ReactNode;
}) {
  return (
    <button
      type="button"
      className="link ins-close"
      title={title}
      aria-label={children === "×" ? title : undefined}
      onClick={onClose}
    >
      {children}
    </button>
  );
}
