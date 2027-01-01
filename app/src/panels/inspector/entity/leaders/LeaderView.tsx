import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import { isEnvoy, leaderClassName, leaderPosting } from "../../../../lib/leaders/leaders";
import { ready, valueOf, WAITING } from "../../../../lib/read";
import { useCountryName } from "../../../../store/browserRows";
import { openCountry } from "../../../../store/commands";
import type { Entry } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EditKey } from "../../../EditField";
import { PageHead } from "../../PageHead";
import { BlockTitle, LinkRow, Properties, PropertyRow } from "../../parts";
import { EntityView } from "../EntityView";
import { ReadPage } from "../ReadPage";
import { RemovalAction } from "../RemovalAction";
import { useLeaderData } from "./useLeaderData";
import "../entity.css";
import { LeaderFields } from "./LeaderFields";
import { useMovable } from "./useMovable";
import { LeaderHead } from "./LeaderHead";
import { LeaderTraits } from "./LeaderTraits";
function About({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const data = useLeaderData();
  const empire = useCountryName(country) ?? `#${country}`;
  const movable = useMovable(leader);
  return (
    <>
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
      <Properties>
        <PropertyRow label={t("core.field.class")}>{leaderClassName(leader, data)}</PropertyRow>
        {isEnvoy(leader) && (
          <PropertyRow label={t("core.field.level")}>{String(leader.level)}</PropertyRow>
        )}
        <PropertyRow label={t("entity.leader.posting")}>{leaderPosting(leader, data)}</PropertyRow>
        {!movable && (
          <LinkRow
            label={t("entity.country.empire")}
            title={t("entity.leader.open_empire")}
            onOpen={() => openCountry(country, empire)}
          >
            {empire}
          </LinkRow>
        )}
        {leader.hired !== null && (
          <PropertyRow label={t("entity.leader.hired")}>{leader.hired}</PropertyRow>
        )}
      </Properties>
    </>
  );
}

function LeaderOverview({
  leader,
  name,
  country,
}: {
  leader: LeaderData;
  name: string;
  country: number;
}) {
  const dismissable = useMovable(leader);
  const empire = useCountryName(country) ?? `#${country}`;
  return (
    <>
      <LeaderHead leader={leader} name={name} />
      <LeaderFields leader={leader} country={country} />
      {!isEnvoy(leader) && <LeaderTraits leader={leader} country={country} />}
      <About leader={leader} country={country} />
      {dismissable && <RemovalAction target={{ kind: "leader", leader, country, empire }} />}
      <EditKey />
    </>
  );
}

function LeaderPage({ entry, country, id }: { entry: Entry; country: number; id: number }) {
  useLeaderData();
  const leaders = usePage("leaders", country);
  const leader = valueOf(leaders)?.find((each) => each.id === id);
  const read = leaders.kind !== "ready" ? leaders : leader === undefined ? WAITING : ready(leader);
  return (
    <ReadPage
      entry={entry}
      kind="leader"
      read={read}
      head={<PageHead name={entry.label} id={id} card={{}} />}
      onRetry={retryPage("leaders", country)}
    >
      {(leader) => <LeaderOverview key={id} leader={leader} name={entry.label} country={country} />}
    </ReadPage>
  );
}

/**
 * A leader: their own Overview, read from the list of the empire that owns them, and the generic
 * entity view on every other tab.
 */
export function LeaderView({ entry }: { entry: Entry }) {
  const ref = entry.ref;
  if (ref.kind !== "leader") return <EntityView entry={entry} />;
  return <LeaderPage entry={entry} country={ref.country} id={ref.id} />;
}
