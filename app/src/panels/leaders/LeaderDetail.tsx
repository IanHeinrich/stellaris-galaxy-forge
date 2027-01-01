import type { LeaderView } from "../../generated/LeaderView";
import { isEnvoy } from "../../lib/leaders/leaders";
import { leaderName } from "../../lib/names";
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
}: {
  leader: LeaderView;
  country: number;
  empire: string;
}) {
  const dismissable = useMovable(leader);
  const name = leaderName(leader);
  return (
    <>
      <LeaderHead leader={leader} name={name} />
      <LeaderFields leader={leader} country={country} />
      {!isEnvoy(leader) && <LeaderTraits leader={leader} country={country} />}
      {dismissable && <RemovalAction target={{ kind: "leader", leader, empire }} />}
    </>
  );
}
