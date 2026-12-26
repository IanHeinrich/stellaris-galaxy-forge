import type { MapKnowledge } from "../../../../generated/MapKnowledge";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useT } from "../../../../store/app/languageStore";
import { revealGalaxy, surveyGalaxy } from "../../../../store/empires/surveys";
import { CountedButton } from "../../../BulkActions";
import { EditRow } from "../../../EditField";
import { FoldBlock } from "../../FoldBlock";
import { AnomaliesNote } from "../KnowledgeNote";
import { PageBlock } from "../PageBlock";

/** How much of the galaxy save empire `country` knows, and the buttons that show it the rest. */
export function MapKnowledgeBlock({ country }: { country: number }) {
  const t = useT();
  const surveys = useCanEdit("surveys");
  const reveals = useCanEdit("reveal_systems");
  if (!surveys && !reveals) return null;
  return (
    <PageBlock
      kind="knowledge"
      ask={{ country, systems: null }}
      title={t("entity.knowledge.title")}
      failed={(error) => t("entity.knowledge.unreadable", { error })}
    >
      {(knowledge) => (
        <Knowledge country={country} knowledge={knowledge} surveys={surveys} reveals={reveals} />
      )}
    </PageBlock>
  );
}

function Knowledge({
  country,
  knowledge,
  surveys,
  reveals,
}: {
  country: number;
  knowledge: MapKnowledge;
  surveys: boolean;
  reveals: boolean;
}) {
  const t = useT();
  const { systems_visited, systems, bodies_surveyed, bodies, anomalies_waiting } = knowledge;
  const known = t("entity.knowledge.systems_known", { known: systems_visited, total: systems });
  return (
    <FoldBlock id="country.knowledge" title={t("entity.knowledge.title")} tail={known} folded>
      <EditRow label={t("entity.knowledge.systems")}>{known}</EditRow>
      {surveys && (
        <EditRow label={t("entity.knowledge.bodies")}>
          {t("entity.knowledge.bodies_surveyed", { known: bodies_surveyed, total: bodies })}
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
      {surveys && <AnomaliesNote waiting={anomalies_waiting} />}
    </FoldBlock>
  );
}
