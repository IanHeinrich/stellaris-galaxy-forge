import type { EmpireSpecies } from "../../../../../generated/EmpireSpecies";
import type { LeaderView } from "../../../../../generated/LeaderView";
import { isEnvoy } from "../../../../../lib/leaders/leaders";
import { speciesFamilies } from "../../../../../lib/leaders/speciesFamilies";
import { leaderName, speciesName } from "../../../../../lib/names";
import { useT } from "../../../../../store/app/languageStore";
import { countryPartEntry } from "../../../../../store/empires/countryParts";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../../store/inspectorStore";
import { useLeadersStore } from "../../../../../store/leaders/leadersStore";
import { Icon } from "../../../../parts";
import { LeaderArt } from "../../leaders/LeaderArt";
import { PageBlock } from "../../PageBlock";
import { CardArt, EmpireCard, NoneHeld } from "./EmpireCard";

/** How many portraits stand in a line at the panel's own width. */
const PORTRAITS = 5;

function Leaders({ country, leaders }: { country: number; leaders: readonly LeaderView[] }) {
  const t = useT();
  const open = useLeadersStore((s) => s.open);
  useGameDataStore((s) => s.names);
  const envoysLast = [...leaders.filter((each) => !isEnvoy(each)), ...leaders.filter(isEnvoy)];
  const shown = envoysLast.slice(0, PORTRAITS);
  return (
    <EmpireCard
      title={t("entity.leaders.heading")}
      count={String(leaders.length)}
      window
      onOpen={() => open(country)}
    >
      {leaders.length === 0 ? (
        <NoneHeld />
      ) : (
        <CardArt className="faces" more={leaders.length - shown.length}>
          {shown.map((leader) => (
            <span key={leader.id} className="empire-face" title={leaderName(leader)}>
              <LeaderArt face={leader.face?.key} leaderClass={leader.class} />
            </span>
          ))}
        </CardArt>
      )}
    </EmpireCard>
  );
}

/** An empire's leaders by portrait, which opens their window; nothing for an empire with none that can't be given any. */
export function LeadersCard({ country }: { country: number }) {
  const t = useT();
  const editable = useCanEdit("leader_roster");
  return (
    <PageBlock
      kind="leaders"
      ask={country}
      title={t("entity.leaders.heading")}
      failed={(error) => t("entity.leaders.unreadable", { error })}
    >
      {(leaders) =>
        leaders.length === 0 && !editable ? null : <Leaders country={country} leaders={leaders} />
      }
    </PageBlock>
  );
}

function Species({ country, list }: { country: number; list: readonly EmpireSpecies[] }) {
  const t = useT();
  const open = useInspectorStore((s) => s.open);
  useGameDataStore((s) => s.names);
  const [first, ...others] = speciesFamilies(list);
  return (
    <EmpireCard
      title={t("entity.species.heading")}
      count={String(others.length + 1)}
      onOpen={() => open(countryPartEntry(country, "species"))}
    >
      <CardArt className="species">
        <Icon className="empire-face" keys={first.face === null ? [] : [first.face.key]} />
        <span>
          <span>{speciesName(first)}</span>
          {others.length > 0 && (
            <span className="muted">{t("entity.overview.and_more", { n: others.length })}</span>
          )}
        </span>
      </CardArt>
    </EmpireCard>
  );
}

/** The species of an empire's pops, its founder species first; nothing for an empire with none. */
export function SpeciesCard({ country }: { country: number }) {
  const t = useT();
  return (
    <PageBlock
      kind="empireSpecies"
      ask={country}
      title={t("entity.species.heading")}
      failed={(error) => t("entity.species.list_unreadable", { error })}
    >
      {(list) => (list.length === 0 ? null : <Species country={country} list={list} />)}
    </PageBlock>
  );
}
