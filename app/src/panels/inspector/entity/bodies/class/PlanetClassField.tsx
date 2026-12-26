import type { ClassLoss } from "../../../../../generated/ClassLoss";
import { msg } from "../../../../../lib/i18n";
import { bodyClassName } from "../../../../../lib/details/labels";
import type { PlanetEditAdapter } from "../../../../../lib/details/picker";
import {
  CLASS_LOOK_NOTE,
  CLASS_TITLE,
  CLASSES_LOOK_NOTE,
  CLASSES_NEED_GAME_DATA,
  CLASSES_TITLE,
  classFieldReason,
  classLossWarnings,
  classRows,
  fewerClassesWarning,
  NO_SHARED_CLASS,
  sharedClassRows,
  type ClassBody,
} from "../../../../../lib/details/planetClass";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { EditNote, EditRow, PickerField } from "../../../../EditField";
import type { IconPickerItem } from "../../../../IconPicker";
import { useNamed } from "../../../../useNamed";
import { PlanetIcon } from "../../../PlanetIcon";

/** A planet the Class field changes: its id and name, and what narrows the classes it may take. */
export interface ClassFieldBody extends ClassBody {
  id: number;
  name: string;
}

/**
 * The class of `bodies`, picked from those the install lets each of them take and sent to
 * `edits`; a colony and a moon narrow them. For one planet the field shows its class; for several
 * the class they share, or how many they have, and a warning names the planets that narrow the list.
 * `losses` says what one planet's colony loses in a class, and a warning says so before the pick.
 */
export function PlanetClassField({
  bodies,
  edits,
  losses = [],
}: {
  bodies: readonly ClassFieldBody[];
  edits: PlanetEditAdapter;
  losses?: readonly ClassLoss[];
}) {
  const t = useT();
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const names = useGameDataStore((s) => s.names);
  const classes = [...new Set(bodies.map((b) => b.class))];
  const label = useNamed([...classes, ...planetClasses.keys()], (key) => bodyClassName(key, names));
  const icon = (key: string, seed?: number) => (
    <PlanetIcon
      planetClass={key}
      sprite={planetClasses.get(key)?.icon_sprite}
      seed={seed}
      discFirst
    />
  );
  const [first] = bodies;
  const several = bodies.length > 1;
  const rows = several
    ? sharedClassRows(bodies, planetClasses, label)
    : classRows(first.class, first.colonised, first.moon, planetClasses, label);
  const items: IconPickerItem[] = rows.map((row) => ({ ...row, icon: icon(row.key) }));
  const reasonKey = several
    ? planetClasses.size === 0
      ? CLASSES_NEED_GAME_DATA
      : items.length === 0
        ? NO_SHARED_CLASS
        : undefined
    : (classFieldReason(first.class, first.colonised, planetClasses) ?? undefined);
  const reason = reasonKey === undefined ? undefined : t(reasonKey);
  const current: IconPickerItem =
    classes.length === 1
      ? { key: first.class, label: label(first.class), icon: icon(first.class, first.id) }
      : {
          key: "",
          label: t("entity.class_field.mixed", {
            count: msg("counts.class", { n: classes.length }),
          }),
        };
  const warning = several ? fewerClassesWarning(bodies, planetClasses) : null;
  return (
    <>
      <EditRow label={t("core.field.class")}>
        <span className="pl-class-field">
          <PickerField
            label={t("core.field.class")}
            title={t(several ? CLASSES_TITLE : CLASS_TITLE)}
            disabledReason={reason}
            current={current}
            items={items}
            onPick={(key) => void edits.setClass(key, first.class, planetClasses)}
          />
        </span>
      </EditRow>
      {warning !== null && <EditNote warn>⚠ {warning}</EditNote>}
      {classLossWarnings(rows, losses).map((line) => (
        <EditNote key={line} warn>
          ⚠ {line}
        </EditNote>
      ))}
      {reason === undefined && (
        <EditNote>{t(several ? CLASSES_LOOK_NOTE : CLASS_LOOK_NOTE)}</EditNote>
      )}
    </>
  );
}
