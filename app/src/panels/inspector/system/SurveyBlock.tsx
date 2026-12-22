import { useState } from "react";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import { revealSystems, surveySystems } from "../../../store/surveys";
import { EditBlock, EditNote } from "../../EditField";
import { EmpireField } from "../EmpireField";
import { useEmpireChoices } from "../useEmpireChoices";

/**
 * What `systems` are to an empire the player picks, theirs at first: every body in them surveyed
 * or no longer so, and the systems revealed. Nothing where the document takes neither edit.
 */
export function SurveyBlock({ systems }: { systems: readonly number[] }) {
  const surveys = useCanEdit("surveys");
  const reveals = useCanEdit("reveal_systems");
  if (!surveys && !reveals) return null;
  return <SurveyFields systems={systems} surveys={surveys} reveals={reveals} />;
}

function SurveyFields({
  systems,
  surveys,
  reveals,
}: {
  systems: readonly number[];
  surveys: boolean;
  reveals: boolean;
}) {
  const t = useT();
  const [picked, setPicked] = useState<number | null>(null);
  const empires = useEmpireChoices();
  const nodes = useGalaxyStore((s) => s.systems);
  const empire = empires.find(({ id }) => id === picked) ?? empires.at(0);
  if (empire === undefined) return null;
  const { id, name } = empire;
  const owned = systems.filter((system) => nodes.get(system)?.owner === id).length;
  return (
    <EditBlock title={t("system.surveys.title")}>
      <EmpireField
        label={t("entity.country.empire")}
        empires={empires}
        current={empire}
        onPick={setPicked}
      />
      {surveys && (
        <>
          <button
            type="button"
            className="edit-wide"
            title={t("system.surveys.survey_hint", { n: systems.length })}
            onClick={() => void surveySystems(id, systems, true)}
          >
            {t("system.surveys.survey", { empire: name })}
          </button>
          <button
            type="button"
            className="edit-wide"
            title={t("system.surveys.unsurvey_hint", { n: systems.length })}
            onClick={() => void surveySystems(id, systems, false)}
          >
            {t("system.surveys.unsurvey", { empire: name })}
          </button>
        </>
      )}
      {reveals && (
        <button
          type="button"
          className="edit-wide"
          onClick={() => void revealSystems(id, systems)}
        >
          {t("system.surveys.reveal", { empire: name })}
        </button>
      )}
      {surveys && owned > 0 && (
        <EditNote>
          {systems.length === 1
            ? t("system.surveys.owned", { empire: name })
            : t("system.surveys.owned_some", { empire: name, n: owned })}
        </EditNote>
      )}
    </EditBlock>
  );
}
