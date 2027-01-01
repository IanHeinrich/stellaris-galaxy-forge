import { useCountryLabel } from "../../store/browserRows";
import { openCountry } from "../../store/commands";
import { InspectorList } from "../inspector/InspectorList";
import { DrillRow } from "../inspector/parts";
import { EmpireSymbol } from "./EmpireSymbol";

/** An empire by its symbol and name, with `tag` at the end, opening its page. */
export function EmpireRow({ country, tag }: { country: number; tag?: string }) {
  const name = useCountryLabel(country);
  return (
    <DrillRow className="ins-prow dip-row" onOpen={() => openCountry(country, name)}>
      <EmpireSymbol country={country} />
      <span className="dip-row-name">{name}</span>
      {tag !== undefined && <span className="muted">{tag}</span>}
    </DrillRow>
  );
}

/** `countries` a row each, the one at `head` marked as `role`. */
export function EmpireRows({
  id,
  countries,
  head,
  role,
}: {
  id: string;
  countries: readonly number[];
  head?: number;
  role?: string;
}) {
  return (
    <InspectorList
      id={id}
      items={countries}
      itemKey={(country) => country}
      row={(country) => <EmpireRow country={country} tag={country === head ? role : undefined} />}
    />
  );
}
