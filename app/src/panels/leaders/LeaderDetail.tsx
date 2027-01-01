import type { LeaderView } from "../../generated/LeaderView";
import { isEnvoy } from "../../lib/leaders/leaders";
import { leaderName } from "../../lib/names";
import { useT } from "../../store/app/languageStore";
import { leaderEntry, useInspectorStore } from "../../store/inspectorStore";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { LeaderFields } from "../inspector/entity/leaders/LeaderFields";
import { useMovable } from "../inspector/entity/leaders/useMovable";
import { LeaderHead } from "../inspector/entity/leaders/LeaderHead";
import { LeaderTraits } from "../inspector/entity/leaders/LeaderTraits";
import { RemovalAction } from "../inspector/entity/RemovalAction";

/** The chosen leader of country `country`, named `empire`: what can be changed, and their traits. */
export function LeaderDetail({
  leader,
  country,
  empire,
  order,
}: {
  leader: LeaderView;
  country: number;
  empire: string;
  /** The leaders on the wall, which the arrows on their page go through. */
  order: readonly number[];
}) {
  const t = useT();
  const dismissable = useMovable(leader);
  const name = leaderName(leader);
  const openPage = () => {
    useLeadersStore.getState().close();
    const { openPage, open } = useInspectorStore.getState();
    openPage({ ref: { kind: "country", id: country }, label: empire });
    open({ ...leaderEntry(country, leader.id, name), order });
  };
  return (
    <>
      <LeaderHead leader={leader} name={name} />
      <LeaderFields leader={leader} country={country} />
      {!isEnvoy(leader) && <LeaderTraits leader={leader} country={country} />}
      {dismissable && <RemovalAction target={{ kind: "leader", leader, country, empire }} />}
      <button
        type="button"
        className="link leader-page"
        title={t("entity.leaders.open_page_title")}
        onClick={openPage}
      >
        {t("entity.leaders.open_page")}
      </button>
    </>
  );
}
