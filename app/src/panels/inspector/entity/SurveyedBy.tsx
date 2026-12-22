import { useCountryLabel, useCountryName } from "../../../store/browserRows";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import { surveyBody } from "../../../store/surveys";
import { EditBlock, EditNote } from "../../EditField";
import { Emblem } from "../../Emblem";
import { Chip } from "../../parts";
import { EmpireField } from "../EmpireField";
import { useEmpireChoice, useEveryEmpire } from "../useEmpireChoices";
import { CountryLink } from "./PlanetColony";
import { RemoveButton } from "./RowParts";

/** One empire that surveyed body `body`: its flag, its name opening its page, and its ✕. */
function Surveyor({ body, id }: { body: number; id: number }) {
  const t = useT();
  const name = useCountryLabel(id);
  const country = useGalaxyStore((s) => s.countries.get(id));
  const { flagKey, color } = useEmpireChoice()(id, name, country);
  return (
    <Chip>
      <Emblem flagKey={flagKey} color={color} />
      <CountryLink id={id} />
      <RemoveButton
        className="flag-remove"
        remove={{
          sends: "SetSurveyed",
          title: t("entity.surveys.remove_title"),
          label: t("entity.surveys.remove_label", { name }),
          run: () => void surveyBody(id, body, false),
        }}
      />
    </Chip>
  );
}

/**
 * The empires that surveyed body `body` of system `system`, and the field that adds one.
 * `anomalyWaits` where the body has an anomaly nobody has found.
 */
export function SurveyedBy({
  body,
  system,
  surveyors,
  anomalyWaits,
}: {
  body: number;
  system: number;
  surveyors: readonly number[];
  anomalyWaits: boolean;
}) {
  const t = useT();
  const owner = useCountryName(useGalaxyStore((s) => s.systems.get(system)?.owner ?? null));
  const empires = useEveryEmpire().filter((empire) => !surveyors.includes(empire.id));
  return (
    <EditBlock title={t("core.field.surveyed_by")}>
      {surveyors.length > 0 && (
        <div className="ins-chips edit-wide">
          {surveyors.map((id) => (
            <Surveyor key={id} body={body} id={id} />
          ))}
        </div>
      )}
      <EmpireField
        label={t("entity.surveys.add")}
        sends="SetSurveyed"
        empires={empires}
        current={null}
        none={t("entity.surveys.choose")}
        onPick={(country) => void surveyBody(country, body, true)}
      />
      {owner !== null && <EditNote>{t("entity.surveys.owned", { empire: owner })}</EditNote>}
      {anomalyWaits && <EditNote>{t("entity.surveys.anomaly_waits")}</EditNote>}
    </EditBlock>
  );
}
