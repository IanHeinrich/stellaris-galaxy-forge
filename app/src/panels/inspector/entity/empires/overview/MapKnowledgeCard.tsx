import type { MapKnowledge } from "../../../../../generated/MapKnowledge";
import { useT } from "../../../../../store/app/languageStore";
import { revealGalaxy, surveyGalaxy } from "../../../../../store/empires/surveys";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useCountryName } from "../../../../../store/browserRows";
import { EditNote } from "../../../../EditField";
import { Icon } from "../../../../parts";
import { AnomaliesNote } from "../../KnowledgeNote";
import { PageBlock } from "../../PageBlock";

const SYSTEM_ICON = "sprite:GFX_text_system";
const SURVEY_ICON = "sprite:GFX_text_science_ship_survey#1";

/** One thing an empire can know of the galaxy: how much it knows, and the button for the rest. */
function Known({
  icon,
  name,
  amount,
  rest,
  action,
  run,
}: {
  icon: string;
  name: string;
  amount: string;
  /** How many are left to know, with no button at none. */
  rest: number;
  action: string;
  run: () => unknown;
}) {
  return (
    <div className="empire-known">
      <Icon className="empire-known-icon" keys={[icon]} />
      <span className="empire-known-name">
        {name}
        <span className="muted">{amount}</span>
      </span>
      {rest > 0 && (
        <button type="button" className="edit-field" onClick={() => void run()}>
          {action}
        </button>
      )}
    </div>
  );
}

function Knowledge({ country, knowledge }: { country: number; knowledge: MapKnowledge }) {
  const t = useT();
  const empire = useCountryName(country) ?? `#${country}`;
  const surveys = useCanEdit("surveys");
  const reveals = useCanEdit("reveal_systems");
  const { systems_visited, systems, bodies_surveyed, bodies, anomalies_waiting } = knowledge;
  return (
    <div className="empire-card still">
      <div className="empire-card-head">
        <span className="empire-card-title">{t("entity.knowledge.title")}</span>
      </div>
      <Known
        icon={SYSTEM_ICON}
        name={t("entity.knowledge.systems")}
        amount={t("entity.knowledge.systems_known", { known: systems_visited, total: systems })}
        rest={reveals ? systems - systems_visited : 0}
        action={t("entity.knowledge.reveal_all")}
        run={() => revealGalaxy(country)}
      />
      {surveys && (
        <Known
          icon={SURVEY_ICON}
          name={t("entity.knowledge.bodies")}
          amount={t("entity.knowledge.bodies_surveyed", { known: bodies_surveyed, total: bodies })}
          rest={bodies - bodies_surveyed}
          action={t("entity.knowledge.survey_all")}
          run={() => surveyGalaxy(country)}
        />
      )}
      {surveys && <AnomaliesNote waiting={anomalies_waiting} />}
      {reveals && (
        <EditNote>
          {t(surveys ? "entity.knowledge.some_systems" : "entity.knowledge.reveal_some", {
            empire,
            block: t("system.surveys.title"),
          })}
        </EditNote>
      )}
    </div>
  );
}

/** How much of the galaxy an empire knows, and the buttons that show it the rest. */
export function MapKnowledgeCard({ country }: { country: number }) {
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
      {(knowledge) => <Knowledge country={country} knowledge={knowledge} />}
    </PageBlock>
  );
}
