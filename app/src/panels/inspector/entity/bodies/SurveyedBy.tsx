import { useCountryName } from "../../../../store/browserRows";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useT } from "../../../../store/app/languageStore";
import { surveyBody } from "../../../../store/empires/surveys";
import { ToggleField } from "../../../EditField";
import { Emblem } from "../../../Emblem";
import type { EmpireChoice } from "../../EmpireField";
import { InspectorList } from "../../InspectorList";
import { byText } from "../../listFilter";
import { Section } from "../../parts";
import { useEmpireChoice, useEveryEmpire } from "../../useEmpireChoices";
import type { PlanetSectionProps } from "./planetSection";

/** Every empire that can have surveyed a body, then whoever else of `surveyors` has. */
function useSurveyorChoices(surveyors: readonly number[]): EmpireChoice[] {
  const countries = useGalaxyStore((s) => s.countries);
  const countryName = useGalaxyStore((s) => s.countryName);
  const choice = useEmpireChoice();
  const empires = useEveryEmpire();
  const listed = new Set(empires.map((empire) => empire.id));
  const others = surveyors.filter((id) => !listed.has(id));
  return [...empires, ...others.map((id) => choice(id, countryName(id), countries.get(id)))];
}

/**
 * The empires that surveyed the body, on one line that opens to a checkbox for each. A page whose
 * document can't change its surveys names the one it knows under About.
 */
export function SurveyedBy({ read, offers }: PlanetSectionProps) {
  const t = useT();
  const { page, details } = read;
  const surveyors = page?.surveyors ?? [];
  const empires = useSurveyorChoices(surveyors);
  const owner = useCountryName(useGalaxyStore((s) => s.systems.get(details.id)?.owner ?? null));
  if (!offers.surveys || page === null) return null;
  const waits = page.anomaly !== null && page.anomaly.found_by.length === 0;
  return (
    <Section
      id="planet.surveyors"
      title={t("core.field.surveyed_by")}
      summary={t("entity.surveys.spread", { count: String(surveyors.length), n: empires.length })}
      startClosed
    >
      <InspectorList
        id="planet.surveyors"
        items={empires}
        itemKey={(empire) => empire.id}
        filter={{ pick: byText((empire) => [empire.name]) }}
        row={({ id, name, flagKey, color }) => (
          <div className="pl-surveyor">
            <ToggleField
              label={name}
              lead={<Emblem flagKey={flagKey} color={color} />}
              checked={surveyors.includes(id)}
              onChange={(on) => void surveyBody(id, page.id, on)}
            />
          </div>
        )}
      />
      {owner !== null && (
        <div className="muted ins-hint">{t("entity.surveys.owned", { empire: owner })}</div>
      )}
      {waits && <div className="muted ins-hint">{t("entity.surveys.anomaly_waits")}</div>}
    </Section>
  );
}
