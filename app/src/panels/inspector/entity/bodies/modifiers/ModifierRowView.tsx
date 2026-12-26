import type { ReactNode } from "react";
import type { ModifierRow } from "../../../../../lib/details/planetPage";
import { useT } from "../../../../../store/app/languageStore";
import { ModifierArt } from "./ModifierArt";
import { PickedCardRow } from "../../picker/PickedCardRow";
import type { Spread } from "../../RowParts";
import { modifierCard } from "./modifierCard";
import { EffectSummary } from "../../../HoverCard";

/**
 * A modifier's row: its first two effects and how long it lasts, its card while the pointer or
 * the focus is on it, and where editable its remove button. With `spread`, the row stands for
 * several planets and says who has it.
 */
export function ModifierRowView({
  row,
  onRemove,
  spread,
  mark,
}: {
  row: ModifierRow;
  onRemove: (() => void) | null;
  spread?: Spread;
  /** Drawn after the name: where a row the page can't edit comes from. */
  mark?: ReactNode;
}) {
  const t = useT();
  const view = row.view;
  const card = modifierCard(row);
  const line =
    card.effects.length === 0 ? (
      card.note
    ) : (
      <>
        <EffectSummary effects={card.effects} />
        {card.note !== undefined && ` · ${card.note}`}
      </>
    );
  return (
    <PickedCardRow
      card={card}
      art={<ModifierArt icon={view?.icon} frame={view?.icon_frame} />}
      mono={view === undefined}
      mark={mark}
      lines={line === undefined ? [] : [{ className: "l2", text: line }]}
      spread={spread}
      remove={
        onRemove === null
          ? null
          : {
              title: row.feature
                ? t("entity.modifiers.remove_feature")
                : t("entity.modifiers.remove"),
              label: t("entity.common.remove_named", { name: card.label }),
              run: onRemove,
            }
      }
    />
  );
}
