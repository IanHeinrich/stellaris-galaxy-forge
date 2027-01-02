import type { OtherEmpire } from "../../generated/OtherEmpire";
import { overlordChoices, signed } from "../../lib/empires/diplomacy";
import { useT } from "../../store/app/languageStore";
import { countryNameIn, useCountryLabel } from "../../store/browserRows";
import { setOverlord } from "../../store/empires/diplomacyEdits";
import { useGalaxyStore } from "../../store/galaxyStore";
import { ComboField, type ComboItem } from "../ComboField";
import { EmpireSymbol } from "./EmpireSymbol";

const NOBODY = "nobody";

/** Who the overlord of `country` is, picked from `empires`, those it has met, or nobody. */
export function OverlordField({
  country,
  overlord,
  empires,
}: {
  country: number;
  overlord: number;
  empires: readonly OtherEmpire[];
}) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const items: ComboItem[] = [
    {
      key: NOBODY,
      label: t("diplomacy.overlord.nobody"),
      detail: t("diplomacy.overlord.free"),
      passedOver: true,
    },
    ...overlordChoices(empires, overlord).map((each) => ({
      key: String(each.country),
      label: countryNameIn(countries, each.country),
      icon: <EmpireSymbol country={each.country} />,
      detail: each.subject
        ? t("diplomacy.overlord.is_subject")
        : each.level !== undefined && signed(each.level),
      disabledReason: each.subject ? t("diplomacy.overlord.is_subject") : undefined,
    })),
  ];
  return (
    <ComboField
      label={t("diplomacy.card.overlord")}
      value={useCountryLabel(overlord)}
      items={items}
      title={t("diplomacy.overlord.hint")}
      more={t("entity.empire_field.more")}
      empty={t("entity.empire_field.empty")}
      onPick={(key) => void setOverlord(country, key === NOBODY ? null : Number(key))}
    />
  );
}
