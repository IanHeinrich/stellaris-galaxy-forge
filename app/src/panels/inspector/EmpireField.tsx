import type { Sends } from "../../lib/knownProblems";
import { useT } from "../../store/languageStore";
import { ComboField, type ComboItem } from "../ComboField";
import { EditRow } from "../EditField";
import { Emblem } from "../Emblem";

/** An empire the field offers: its name, and what its emblem is drawn from. */
export interface EmpireChoice {
  id: number;
  name: string;
  /** `empireFlagKey` of the empire; null for one without a flag. */
  flagKey: string | null;
  /** Its map colour as CSS, shown until the flag is drawn. */
  color: string;
}

/** The choice of no empire, for a field that offers it. */
export interface UnownedChoice {
  /** Why it can't be picked, while the empires can. */
  disabledReason?: string;
  onPick: () => void;
}

const UNOWNED = "unowned";

interface EmpireComboProps {
  label: string;
  /** The op a pick sends; null for a field that edits something of the app's own. */
  sends: Sends | null;
  empires: readonly EmpireChoice[];
  current: EmpireChoice | null;
  /** What it shows while `current` is null, in place of "Unowned". */
  none?: string;
  unowned?: UnownedChoice;
  disabledReason?: string;
  onPick: (id: number) => void;
}

/**
 * An empire picked by name from `empires`, in their order, each beside its flag.
 * `current` is the empire that holds it now, null for none. `unowned`, where given, is listed
 * before the empires.
 */
export function EmpireCombo({
  label,
  sends,
  empires,
  current,
  none,
  unowned,
  disabledReason,
  onPick,
}: EmpireComboProps) {
  const t = useT();
  const items: ComboItem[] = empires.map(({ id, name, flagKey, color }) => ({
    key: String(id),
    label: name,
    icon: <Emblem flagKey={flagKey} color={color} />,
  }));
  if (unowned !== undefined) {
    items.unshift({
      key: UNOWNED,
      label: t("entity.empire_field.unowned"),
      icon: null,
      disabledReason: unowned.disabledReason,
      passedOver: true,
    });
  }
  return (
    <ComboField
      label={label}
      sends={sends}
      value={current?.name ?? none ?? t("entity.empire_field.unowned")}
      items={items}
      disabledReason={disabledReason}
      title={t("entity.empire_field.find_hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => (key === UNOWNED ? unowned?.onPick() : onPick(Number(key)))}
    />
  );
}

/** The same as a row of an edit block, under its label. */
export function EmpireField(props: EmpireComboProps) {
  return (
    <EditRow label={props.label}>
      <EmpireCombo {...props} />
    </EditRow>
  );
}
