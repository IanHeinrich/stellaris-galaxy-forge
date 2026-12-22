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

function OwnerRow({ system, owner }: { system: number; owner: number | null }) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const types = useGameDataStore((s) => s.countryTypes);
  const ownerName = useCountryName(owner) ?? "";
  const choice = useEmpireChoice();
  const rows = newOwnerRows(useEmpireGroups(), types, owner);
  // An owned system is refused for what it is, so one empire's answer is every empire's. An
  // unowned one needs an outpost the empire can build, so only the pick itself can tell.
  const check: Op | null =
    owner === null || rows.length === 0
      ? null
      : { type: "SetSystemOwner", system, country: rows[0].id };
  const refusal = useOpCheck(check, null);
  const unownedRefusal = useOpCheck(
    owner === null ? null : { type: "SetSystemOwner", system, country: null },
    null,
  );
  return (
    <EmpireField
      label={t("core.field.owner")}
      empires={rows.map((row) => choice(row.id, row.name, row.country))}
      current={owner === null ? null : choice(owner, ownerName, countries.get(owner))}
      unowned={
        owner === null
          ? undefined
          : {
              disabledReason: unownedRefusal ?? undefined,
              onPick: () => void giveSystem(system, null),
            }
      }
      disabledReason={refusal ?? undefined}
      onPick={(country) => void giveSystem(system, country)}
    />
  );
}

/** Who owns the system, as a field that gives it to an empire or makes it unowned. */
export function OwnerBlock({ system }: { system: SystemNode }) {
  const t = useT();
  const editable = useCanEdit("set_system_owner");
  if (!editable) return null;
  return (
    <EditBlock title={t("entity.country.empire")}>
      <OwnerRow system={system.id} owner={system.owner} />
    </EditBlock>
  );
}
