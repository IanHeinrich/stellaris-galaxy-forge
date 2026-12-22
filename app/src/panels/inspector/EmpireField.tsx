import { useT } from "../../store/languageStore";
import { ComboEditRow } from "../ComboField";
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

/**
 * An empire picked by name from `empires`, in their order, each beside its flag.
 * `current` is the empire that holds it now, null for none.
 */
export function EmpireField({
  label,
  empires,
  current,
  disabledReason,
  onPick,
}: {
  label: string;
  empires: readonly EmpireChoice[];
  current: EmpireChoice | null;
  disabledReason?: string;
  onPick: (id: number) => void;
}) {
  const t = useT();
  return (
    <ComboEditRow
      label={label}
      value={current === null ? t("entity.system_field.no_owner") : current.name}
      items={empires.map(({ id, name, flagKey, color }) => ({
        key: String(id),
        label: name,
        icon: <Emblem flagKey={flagKey} color={color} />,
      }))}
      disabledReason={disabledReason}
      title={t("entity.empire_field.find_hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => onPick(Number(key))}
    />
  );
}
