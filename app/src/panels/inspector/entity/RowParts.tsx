import type { ReactNode } from "react";
import { capabilityFor } from "../../../lib/entities";
import { useCountryLabel } from "../../../store/browserRows";
import { useT } from "../../../store/app/languageStore";
import { useFocusHandedOn } from "../../useKeptFocus";
import { DrillLink, PropertyRow, Swatch } from "../parts";
import { useOpenEntity } from "./useEntity";

/** The button that takes a row's thing off its body. */
export interface RemoveAction {
  title: string;
  label: string;
  run: () => void;
  /** It can't be taken off now; `title` says why. */
  disabled?: boolean;
  /** The id of what describes the row, while it shows. */
  describedBy?: string;
}

/** A row's ✕ button, which runs `remove` and hands its focus on where the row goes. */
export function RemoveButton({
  remove,
  className = "",
}: {
  remove: RemoveAction;
  className?: string;
}) {
  const [ref, pressed] = useFocusHandedOn();
  return (
    <button
      ref={ref}
      type="button"
      className={`row-remove ${className}`.trimEnd()}
      title={remove.title}
      aria-label={remove.label}
      aria-describedby={remove.describedBy}
      disabled={remove.disabled}
      onClick={() => {
        pressed();
        remove.run();
      }}
    >
      ✕
    </button>
  );
}

/**
 * Who of several selected bodies has a row, and the buttons that act on it; drawn under the row's
 * other lines.
 */
export interface Spread {
  line: string;
  actions: ReactNode;
}

/** A spread row's line saying who has it, and its buttons under it. */
export function SpreadLines({ spread }: { spread: Spread | undefined }) {
  if (spread === undefined) return null;
  return (
    <>
      <span className="l3">{spread.line}</span>
      <span className="pl-spread-acts">{spread.actions}</span>
    </>
  );
}

/** A button of a spread row, which hands its focus on where it goes. */
function SpreadButton({
  title,
  onPress,
  children,
}: {
  title: string;
  onPress: () => void;
  children: string;
}) {
  const [ref, pressed] = useFocusHandedOn();
  return (
    <button
      ref={ref}
      type="button"
      className="dp-amount"
      title={title}
      onClick={() => {
        pressed();
        onPress();
      }}
    >
      {children}
    </button>
  );
}

/**
 * A spread row's buttons: Add to the `lacking` bodies without it, where any lack it, and Remove
 * from the `holders` that have it.
 */
export function SpreadActions({
  lacking,
  holders,
  addTitle,
  removeTitle,
  onAdd,
  onRemove,
}: {
  lacking: number;
  holders: number;
  addTitle: string;
  removeTitle: string;
  onAdd: () => void;
  onRemove: () => void;
}) {
  const t = useT();
  return (
    <>
      {lacking > 0 && (
        <SpreadButton title={addTitle} onPress={onAdd}>
          {t("entity.spread.add_to_others", { count: lacking })}
        </SpreadButton>
      )}
      <SpreadButton title={removeTitle} onPress={onRemove}>
        {t("entity.spread.remove_from", { count: holders })}
      </SpreadButton>
    </>
  );
}

/** A row naming a country, whose name opens its page. */
export function CountryRow({ label, id }: { label: string; id: number }) {
  return (
    <PropertyRow label={label}>
      <span className="pl-country">
        <Swatch owner={id} />
        <CountryLink id={id} />
      </span>
    </PropertyRow>
  );
}

/** Country `id`'s name, opening its page. */
export function CountryLink({ id }: { id: number }) {
  const opener = useOpenEntity();
  const name = useCountryLabel(id);
  const t = useT();
  return (
    <DrillLink
      requires={capabilityFor("country")}
      title={t("entity.colony.open_empire")}
      onOpen={() => opener.open({ kind: "country", id }, name)}
    >
      {name}
    </DrillLink>
  );
}
