import type { ReactNode } from "react";
import { useCountryLabel } from "../../store/browserRows";
import { openCountry } from "../../store/commands";
import { InspectorList } from "../inspector/InspectorList";
import { DrillRow } from "../inspector/parts";
import { EmpireSymbol } from "./EmpireSymbol";

/** An empire by its symbol and name, with `tag` at the end, opening its page, and `action` beside it. */
export function EmpireRow({
  country,
  tag,
  action,
}: {
  country: number;
  tag?: string;
  action?: ReactNode;
}) {
  const name = useCountryLabel(country);
  const row = (
    <DrillRow className="ins-prow dip-row" onOpen={() => openCountry(country, name)}>
      <EmpireSymbol country={country} />
      <span className="dip-row-name">{name}</span>
      {tag !== undefined && <span className="muted">{tag}</span>}
    </DrillRow>
  );
  if (action === undefined) return row;
  return (
    <div className="dip-row-acting">
      {row}
      {action}
    </div>
  );
}

/** `countries` a row each, the one at `head` marked as `role`, each with `action` beside it. */
export function EmpireRows({
  id,
  countries,
  head,
  role,
  action,
}: {
  id: string;
  countries: readonly number[];
  head?: number;
  role?: string;
  action?: (country: number) => ReactNode;
}) {
  return (
    <InspectorList
      id={id}
      items={countries}
      itemKey={(country) => country}
      row={(country) => (
        <EmpireRow
          country={country}
          tag={country === head ? role : undefined}
          action={action?.(country)}
        />
      )}
    />
  );
}
