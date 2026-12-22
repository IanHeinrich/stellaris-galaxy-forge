import { useCanEdit } from "../../../store/fileSessionStore";
import { useT } from "../../../store/languageStore";
import { revealGalaxy, surveyGalaxy } from "../../../store/surveys";
import { CountedButton } from "../../BulkActions";
import { EditBlock, EditRow } from "../../EditField";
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
  const known = useMapKnowledge(country);
  if (known === undefined) return null;
  const { systems_visited, systems, bodies_surveyed, bodies } = known;
  return (
    <>
      <EditRow label={t("entity.knowledge.systems")}>
        {t("entity.knowledge.of", { known: systems_visited, total: systems })}
      </EditRow>
      {surveys && (
        <EditRow label={t("entity.knowledge.bodies")}>
          {t("entity.knowledge.of", { known: bodies_surveyed, total: bodies })}
        </EditRow>
      )}
      {surveys && (
        <CountedButton
          className="edit-wide"
          label={t("entity.knowledge.survey_all")}
          count={bodies - bodies_surveyed}
          run={() => surveyGalaxy(country)}
        />
      )}
      {reveals && (
        <CountedButton
          className="edit-wide"
          label={t("entity.knowledge.reveal_all")}
          count={systems - systems_visited}
          run={() => revealGalaxy(country)}
        />
      )}
    </>
  );
}
