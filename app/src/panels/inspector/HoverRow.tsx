import type { ReactNode } from "react";
import { useHoverCard } from "./useHoverCard";

/**
 * A row whose card shows while the pointer or the focus is on it. With a `label` the row is a group
 * of that name, which the card describes; `focusable`, it takes the focus itself, where nothing in
 * it does. `children` is handed the card's id while it shows, for the button it describes instead.
 */
export function HoverRow({
  className,
  label,
  focusable = false,
  card,
  children,
}: {
  className?: string;
  label?: string;
  focusable?: boolean;
  /** The card, by its own id and the row's; `null` where there is none to show. */
  card: ((cardId: string, rowId: string) => ReactNode) | null;
  children: (describedBy: string | undefined) => ReactNode;
}) {
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  return (
    <div
      id={id}
      className={className}
      role={label === undefined ? undefined : "group"}
      aria-label={label}
      tabIndex={focusable ? 0 : undefined}
      aria-describedby={label === undefined ? undefined : describedBy}
      {...hover}
      {...focus}
    >
      {children(describedBy)}
      {shown && card?.(cardId, id)}
    </div>
  );
}
