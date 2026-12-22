import { useCanEdit } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import { revealGalaxy, surveyGalaxy } from "../../../store/surveys";
import { CountedButton } from "../../BulkActions";
import { EditBlock, EditRow } from "../../EditField";
import { KnowledgeNote } from "./KnowledgeNote";
import { useMapKnowledge } from "./useEntity";

/** How much of the galaxy save empire `country` knows, and the buttons that show it the rest. */
export function MapKnowledgeBlock({ country }: { country: number }) {
  const t = useT();
  const surveys = useCanEdit("surveys");
  const reveals = useCanEdit("reveal_systems");
  if (!surveys && !reveals) return null;
  return (
    <EditBlock title={t("entity.knowledge.title")}>
      <Knowledge country={country} surveys={surveys} reveals={reveals} />
    </EditBlock>
  );
}

function Knowledge({
  country,
  surveys,
  reveals,
}: {
  country: number;
  surveys: boolean;
  reveals: boolean;
}) {
  const t = useT();
  const read = useMapKnowledge(country);
  if (read.error !== undefined || read.value === undefined) {
    return <KnowledgeNote read={read} surveys={surveys} />;
  }
  const { systems_visited, systems, bodies_surveyed, bodies } = read.value;
  return (
    <>
      <EditRow label={t("entity.knowledge.systems")}>
        {t("entity.knowledge.systems_known", { known: systems_visited, total: systems })}
      </EditRow>
      {surveys && (
        <EditRow label={t("entity.knowledge.bodies")}>
          {t("entity.knowledge.bodies_surveyed", { known: bodies_surveyed, total: bodies })}
        </EditRow>
      )}
      {surveys && (
        <CountedButton
          className="edit-wide"
          label={t("entity.knowledge.survey_all")}
          sends={bodies === 1 ? "SetSurveyed" : "SetSurveyedBodies"}
          count={bodies - bodies_surveyed}
          run={() => surveyGalaxy(country)}
        />
      )}
      {reveals && (
        <CountedButton
          className="edit-wide"
          label={t("entity.knowledge.reveal_all")}
          sends="AddVisitedSystems"
          count={systems - systems_visited}
          run={() => revealGalaxy(country)}
        />
      )}
      <KnowledgeNote read={read} surveys={surveys} />
    </>
  );
}
