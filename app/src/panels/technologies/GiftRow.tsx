import type { ReactNode } from "react";
import { HoverCard } from "../inspector/HoverCard";
import { HoverRow } from "../inspector/HoverRow";
import { GiftIcon } from "./GiftIcon";

/**
 * Something a technology unlocks or is given by: its card has its picture and what the game says
 * of it. `children` is a control beside its kind, which takes the focus in place of the row.
 */
export function GiftRow({
  item: { name, icon, description },
  kind,
  children,
}: {
  item: { name: string; icon: string | null; description: string | null };
  kind: string | undefined;
  children?: ReactNode;
}) {
  const told = icon !== null || description !== null;
  return (
    <HoverRow
      className="tech-fact tech-given"
      label={told ? name : undefined}
      focusable={told && children === undefined}
      card={
        told
          ? (cardId, rowId) => (
              <HoverCard
                id={cardId}
                rowId={rowId}
                beside=".browse-detail"
                lead={<GiftIcon icon={icon} large />}
                item={{
                  label: name,
                  category: kind,
                  effects: [],
                  ...(description !== null && { description }),
                }}
              />
            )
          : null
      }
    >
      {() => (
        <>
          <GiftIcon icon={icon} />
          <span>{name}</span>
          <span className="muted">
            {kind}
            {children}
          </span>
        </>
      )}
    </HoverRow>
  );
}
