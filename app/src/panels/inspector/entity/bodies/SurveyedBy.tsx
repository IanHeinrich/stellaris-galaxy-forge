import { useState } from "react";
import type { PlanetPage } from "../../../../generated/PlanetPage";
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

/** `surveyors` and everyone who was one of them since the page opened. */
function useEverySurveyor(surveyors: readonly number[]): readonly number[] {
  const [seen, setSeen] = useState(surveyors);
  const added = surveyors.filter((id) => !seen.includes(id));
  if (added.length === 0) return seen;
  const every = [...seen, ...added];
  setSeen(every);
  return every;
}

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

/** A checkbox for each of `empires`, those that surveyed `page`'s body as the list opened first. */
function SurveyorList({ page, empires }: { page: PlanetPage; empires: readonly EmpireChoice[] }) {
  const [first] = useState(page.surveyors);
  return (
    <InspectorList
      id="planet.surveyors"
      items={[
        ...empires.filter((empire) => first.includes(empire.id)),
        ...empires.filter((empire) => !first.includes(empire.id)),
      ]}
      itemKey={(empire) => empire.id}
      filter={{ pick: byText((empire) => [empire.name]) }}
      row={({ id, name, flagKey, color }) => (
        <div className="pl-surveyor">
          <ToggleField
            label={name}
            lead={<Emblem flagKey={flagKey} color={color} />}
            checked={page.surveyors.includes(id)}
            onChange={(on) => void surveyBody(id, page.id, on)}
          />
        </div>
      )}
    />
  );
}

function SurveyorSection({ page, system }: { page: PlanetPage; system: number }) {
  const t = useT();
  const empires = useSurveyorChoices(useEverySurveyor(page.surveyors));
  const owner = useCountryName(useGalaxyStore((s) => s.systems.get(system)?.owner ?? null));
  const waits = page.anomaly !== null && page.anomaly.found_by.length === 0;
  return (
    <Section
      id="planet.surveyors"
      title={t("core.field.surveyed_by")}
      summary={t("entity.surveys.spread", {
        count: String(page.surveyors.length),
        n: empires.length,
      })}
      startClosed
    >
      <SurveyorList page={page} empires={empires} />
      {owner !== null && (
        <div className="muted ins-hint">{t("entity.surveys.owned", { empire: owner })}</div>
      )}
      {waits && <div className="muted ins-hint">{t("entity.surveys.anomaly_waits")}</div>}
    </Section>
  );
}

/**
 * The empires that surveyed the body, on one line that opens to a checkbox for each. A page whose
 * document can't change its surveys names the one it knows under About.
 */
export function SurveyedBy({ read, offers }: PlanetSectionProps) {
  const { page, details } = read;
  if (!offers.surveys || page === null) return null;
  return <SurveyorSection key={page.id} page={page} system={details.id} />;
}
