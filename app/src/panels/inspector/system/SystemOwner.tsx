import type { CountryNode } from "../../../generated/CountryNode";
import type { Op } from "../../../generated/Op";
import type { SystemNode } from "../../../generated/SystemNode";
import { empireGroups, newOwnerRows } from "../../../lib/browserRows";
import { empireFlagKey } from "../../../lib/details/fleets";
import { ownerSwatch } from "../../../lib/ownership";
import { toCss } from "../../../lib/visual/color";
import { rowLookups, useCountryName } from "../../../store/browserRows";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../store/languageStore";
import { useOwnership } from "../../../store/ownership";
import { giveSystem } from "../../../store/systemHandover";
import { EditBlock } from "../../EditField";
import { useOpCheck } from "../../useOpCheck";
import { EmpireField, type EmpireChoice } from "../EmpireField";

function OwnerRow({ system, owner }: { system: number; owner: number | null }) {
  const t = useT();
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
    color: toCss(ownerSwatch(id, ownership, countries, mapColors)),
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
