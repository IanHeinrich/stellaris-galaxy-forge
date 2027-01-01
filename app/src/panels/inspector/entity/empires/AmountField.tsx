import { setStoredResourceOp, type StoredRow } from "../../../../lib/empires/storedResources";
import { useT } from "../../../../store/app/languageStore";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { TextField } from "../../../EditField";

/** An amount as the game's top bar shows it; the save keeps a fraction. */
const whole = (amount: number) => Math.round(amount) || 0;

/** The field for how much of a resource an empire has stored. */
export function AmountField({
  country,
  row,
  title,
  ...focus
}: {
  country: number;
  row: StoredRow;
  /** What it says on hover, where not what setting it does. */
  title?: string;
  autoFocus?: boolean;
  onDone?: () => void;
}) {
  const t = useT();
  const defs = useGameDataStore((s) => s.strategicResources);
  const set = (typed: number) => {
    const amount = whole(typed);
    if (amount !== whole(row.amount)) {
      applyOp(setStoredResourceOp(country, row.resource, amount, defs));
    }
  };
  return (
    <TextField
      kind="number"
      label={row.name}
      title={title ?? t("entity.stored.hint")}
      value={whole(row.amount)}
      onCommit={set}
      {...focus}
    />
  );
}
