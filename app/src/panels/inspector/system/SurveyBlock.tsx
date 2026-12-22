import { useState } from "react";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import { revealSystems, surveySystems } from "../../../store/surveys";
import { CountedButton } from "../../BulkActions";
import { EditBlock, EditNote } from "../../EditField";
import { EmpireField, type EmpireChoice } from "../EmpireField";
import { KnowledgeNote } from "../entity/KnowledgeNote";
import { useMapKnowledge } from "../entity/useEntity";
import { useEveryEmpire } from "../useEmpireChoices";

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

interface SurveyProps {
  systems: readonly number[];
  surveys: boolean;
  reveals: boolean;
}

function SurveyFields(props: SurveyProps) {
  const t = useT();
  const [picked, setPicked] = useState<number | null>(null);
  const empires = useEveryEmpire();
  const empire = empires.find(({ id }) => id === picked) ?? empires.at(0);
  if (empire === undefined) return null;
  return (
    <EditBlock title={t("system.surveys.title")}>
      <EmpireField
        label={t("entity.country.empire")}
        sends={null}
        empires={empires}
        current={empire}
        onPick={setPicked}
      />
      <SurveyButtons {...props} empire={empire} />
    </EditBlock>
  );
}

/** What is left to do for `empire` in the systems, counted on each button. */
function SurveyButtons({
  systems,
  surveys,
  reveals,
  empire,
}: SurveyProps & { empire: EmpireChoice }) {
  const t = useT();
  const nodes = useGalaxyStore((s) => s.systems);
  const { id, name } = empire;
  const read = useMapKnowledge(id, systems);
  const known = read.error === undefined ? read.value : undefined;
  const survey = known?.bodies === 1 ? "SetSurveyed" : "SetSurveyedBodies";
  const owned = systems.filter((system) => nodes.get(system)?.owner === id).length;
  return (
    <>
      {surveys && (
        <>
          <CountedButton
            className="edit-wide"
            label={t("system.surveys.survey")}
            sends={survey}
            count={known && known.bodies - known.bodies_surveyed}
            run={() => surveySystems(id, systems, true)}
          />
          <CountedButton
            className="edit-wide"
            label={t("system.surveys.unsurvey")}
            sends={survey}
            count={known?.bodies_surveyed}
            run={() => surveySystems(id, systems, false)}
          />
        </>
      )}
      {reveals && (
        <CountedButton
          className="edit-wide"
          label={t("system.surveys.reveal")}
          sends={systems.length === 1 ? "AddVisitedSystem" : "AddVisitedSystems"}
          count={known && known.systems - known.systems_visited}
          run={() => revealSystems(id, systems)}
        />
      )}
      <KnowledgeNote read={read} surveys={surveys} />
      {surveys && owned > 0 && (
        <EditNote>
          {systems.length === 1
            ? t("system.surveys.owned", { empire: name })
            : t("system.surveys.owned_some", { empire: name, n: owned })}
        </EditNote>
      )}
    </>
  );
}
