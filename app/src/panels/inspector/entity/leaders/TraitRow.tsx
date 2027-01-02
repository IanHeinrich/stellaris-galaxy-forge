import type { ReactNode } from "react";
import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import { traitWords } from "../../../../lib/leaders/leaderTraits";
import { useT } from "../../../../store/app/languageStore";
import type { CardItem } from "../../HoverCard";
import { PickedCardRow } from "../picker/PickedCardRow";
import { PickedRow, type PickedLine } from "../picker/PickedRow";
import { TraitIcon } from "./TraitIcon";

/**
 * One trait of a leader or a species: its icon and name, with its card on hover or focus, the
 * `notes` and what it `does` under them, and its remove button where `onRemove` is given. Without `known`, the game
 * data doesn't define it, and it is named by its key.
 */
export function TraitRow({
  trait,
  known,
  notes = [],
  does = null,
  onRemove,
}: {
  trait: string;
  known: { view: Pick<LeaderTraitView, "icon">; card: CardItem } | null;
  notes?: readonly string[];
  does?: ReactNode;
  onRemove: (() => void) | null;
}) {
  const t = useT();
  const name = known?.card.label ?? traitWords(trait);
  const lines = notes.map((text): PickedLine => ({ className: "l2 warn", text }));
  if (does !== null) lines.push({ className: "trait-does", text: does });
  const remove = onRemove && {
    title: t("entity.leader.remove_trait"),
    label: t("entity.common.remove_named", { name }),
    run: onRemove,
  };
  if (known === null) return <PickedRow art={null} name={name} lines={lines} remove={remove} />;
  return (
    <PickedCardRow
      card={known.card}
      art={<TraitIcon view={known.view} />}
      lines={lines}
      remove={remove}
    />
  );
}
