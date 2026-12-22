import type { ReactNode } from "react";
import { HoverCard, type CardItem } from "../HoverCard";
import { useHoverCard } from "../useHoverCard";
import { PickedRow, type PickedLine } from "./PickedRow";
import type { RemoveAction, Spread } from "./RowParts";

/**
 * A [`PickedRow`] named by its `card`, which shows while the pointer or the focus is on it. A row
 * without a remove button takes the focus itself, and whichever has the focus names the card as
 * its description.
 */
export function PickedCardRow({
  card,
  art,
  mono,
  mark,
  lines,
  spread,
  remove,
}: {
  card: CardItem;
  art: ReactNode;
  mono?: boolean;
  mark?: ReactNode;
  lines: readonly PickedLine[];
  spread?: Spread;
  remove: Omit<RemoveAction, "describedBy"> | null;
}) {
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  const focusable = remove === null;
  return (
    <div
      id={id}
      role={focusable ? "group" : undefined}
      aria-label={focusable ? card.label : undefined}
      tabIndex={focusable ? 0 : undefined}
      aria-describedby={focusable ? describedBy : undefined}
      {...hover}
      {...focus}
    >
      <PickedRow
        art={art}
        name={card.label}
        mono={mono}
        mark={mark}
        lines={lines}
        spread={spread}
        remove={remove === null ? null : { ...remove, describedBy }}
      />
      {shown && <HoverCard id={cardId} item={card} rowId={id} />}
    </div>
  );
}
