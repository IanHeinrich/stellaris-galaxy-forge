import type { CountryNode } from "../../../generated/CountryNode";
import type { Op } from "../../../generated/Op";
import type { SystemNode } from "../../../generated/SystemNode";
import { empireGroups, newOwnerRows } from "../../../lib/browserRows";
import { empireFlagKey } from "../../../lib/details/fleets";
import { rowLookups, useCountryName } from "../../../store/browserRows";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../store/languageStore";
import { useOwnership } from "../../../store/ownership";
import { EditBlock } from "../../EditField";
import { useApplyOp } from "../../useApplyOp";
import { useOpCheck } from "../../useOpCheck";
import { EmpireField, type EmpireChoice } from "../EmpireField";
import { ownerCss } from "../ownerCss";

function OwnerRow({ system, owner }: { system: number; owner: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const countries = useGalaxyStore((s) => s.countries);
  const systems = useGalaxyStore((s) => s.systems);
  const types = useGameDataStore((s) => s.countryTypes);
  const names = useGameDataStore((s) => s.names);
  const mapColors = useGameDataStore((s) => s.mapColors);
  const ownership = useOwnership();
  const ownerName = useCountryName(owner) ?? "";
  const choice = (id: number, name: string, country: CountryNode | undefined): EmpireChoice => ({
    id,
    name,
    flagKey: empireFlagKey(country),
    color: ownerCss(id, { countries, mapColors, table: ownership.table }),
  });
  const rows = useTextMemo(
    () =>
      newOwnerRows(
        empireGroups(countries, types, rowLookups(systems, names), ownership),
        types,
        owner,
      ),
    [countries, types, systems, names, ownership, owner],
  );
  const give = (country: number): Op => ({ type: "SetSystemOwner", system, country });
  // The core refuses for what the system and its owner are, so one empire's answer is every
  // empire's. An edit elsewhere can leave the owner on its last colony, so any edit asks again.
  const refusal = useOpCheck(rows.length === 0 ? null : give(rows[0].id), null);
  return (
    <EmpireField
      label={t("core.field.owner")}
      empires={rows.map((row) => choice(row.id, row.name, row.country))}
      current={choice(owner, ownerName, countries.get(owner))}
      disabledReason={refusal ?? undefined}
      onPick={(country) => applyOp(give(country))}
    />
  );
}

/** Who owns the system, as a field that hands it to another empire; nothing where none owns it. */
export function OwnerBlock({ system }: { system: SystemNode }) {
  const t = useT();
  const editable = useCanEdit("set_system_owner");
  if (!editable || system.owner === null) return null;
  return (
    <EditBlock title={t("entity.country.empire")}>
      <OwnerRow system={system.id} owner={system.owner} />
    </EditBlock>
  );
}
