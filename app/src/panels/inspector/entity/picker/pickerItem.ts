import { t } from "../../../../lib/i18n";
import type { CardItem } from "../../HoverCard";
import type { PickerButton } from "./PickerMenu";

/**
 * The one Add button of the row of `name`. `held` says who has it already and `refused` why it
 * can't be added, either of which turns the button off.
 */
export function addButton(
  name: string,
  { held = null, refused = null }: { held?: string | null; refused?: string | null } = {},
): PickerButton {
  const label = t("entity.picker.add_named", { name });
  const off = held ?? refused;
  return {
    text: t(held === null ? "entity.picker.add" : "entity.modifier_picker.has_it"),
    label,
    title: off ?? label,
    disabled: off !== null,
  };
}

/**
 * The card of a row, with why `button`, the one the player stands on, is off: a warning, unless it was
 * the player's `own` add that turned it off.
 */
export function pickerCard(
  card: CardItem,
  button: PickerButton | undefined,
  own = false,
): CardItem {
  if (button?.disabled !== true || button.saidByField === true) return card;
  if (!own) return { ...card, warn: [button.title, ...(card.warn ?? [])] };
  return { ...card, note: [button.title, ...(card.note ? [card.note] : [])].join("\n") };
}
