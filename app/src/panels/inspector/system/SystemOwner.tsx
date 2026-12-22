import type { Op } from "../../../generated/Op";
import type { SystemNode } from "../../../generated/SystemNode";
import { newOwnerRows } from "../../../lib/browserRows";
import { useCountryName } from "../../../store/browserRows";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { giveSystem } from "../../../store/systemHandover";
import { EditBlock } from "../../EditField";
import { useOpCheck } from "../../useOpCheck";
import { EmpireField } from "../EmpireField";
import { useEmpireChoice, useEmpireGroups } from "../useEmpireChoices";

function OwnerRow({ system, owner }: { system: number; owner: number }) {
  const t = useT();
  const country = useGalaxyStore((s) => s.countries.get(owner));
  const types = useGameDataStore((s) => s.countryTypes);
  const ownerName = useCountryName(owner) ?? "";
  const choice = useEmpireChoice();
  const rows = newOwnerRows(useEmpireGroups(), types, owner);
  // The core refuses for what the system is, so one empire's answer is every empire's.
  const check: Op | null =
    rows.length === 0 ? null : { type: "SetSystemOwner", system, country: rows[0].id };
  const refusal = useOpCheck(check, null);
  return (
    <EmpireField
      label={t("core.field.owner")}
      empires={rows.map((row) => choice(row.id, row.name, row.country))}
      current={choice(owner, ownerName, country)}
      disabledReason={refusal ?? undefined}
      onPick={(country) => void giveSystem(system, country)}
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
