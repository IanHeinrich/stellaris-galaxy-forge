import type { LeaderView } from "../../../../generated/LeaderView";
import { capabilityFor } from "../../../../lib/entities";
import {
  isEnvoy,
  leaderRank,
  leaderRole,
  leaderStanding,
  type LeaderData,
} from "../../../../lib/leaders/leaders";
import { leaderName } from "../../../../lib/names";
import { useT } from "../../../../store/app/languageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { Dotted, DrillRow } from "../../parts";
import { LeaderArt } from "./LeaderArt";
import { RankedClass, RankMark } from "./LeaderRank";
import { TraitIcon } from "./TraitIcon";

/** The icons of a leader's traits, each named on hover; one the game data lacks has none. */
function LeaderTraits({ traits }: { traits: readonly string[] }) {
  const views = useGameDataStore((s) => s.leaderTraits);
  const known = traits.flatMap((trait) => views.get(trait) ?? []);
  if (known.length === 0) return null;
  return (
    <span className="leader-traits">
      {known.map((view, i) => (
        <span key={i} title={view.name}>
          <TraitIcon view={view} lazy />
        </span>
      ))}
    </span>
  );
}

/** A leader: their portrait, name, class, role, traits and level, with the game's mark for a rank. */
export function LeaderRow({
  leader,
  data,
  onOpen,
}: {
  leader: LeaderView;
  data: LeaderData;
  onOpen(name: string): void;
}) {
  const t = useT();
  const name = leaderName(leader);
  const rank = leaderRank(leader, data);
  return (
    <DrillRow
      className="ins-prow faced leader-row"
      requires={capabilityFor("leader")}
      onOpen={() => onOpen(name)}
    >
      <span className="row-face">
        <LeaderArt face={leader.face?.key} leaderClass={leader.class} />
      </span>
      <span>
        <span className="l1">
          <span className="ins-leader-name" title={name}>
            {name}
          </span>
        </span>
        <span className="l2">
          <Dotted parts={[<RankedClass leader={leader} data={data} />, leaderRole(leader, data)]} />
        </span>
        <LeaderTraits traits={leader.traits} />
      </span>
      <span className="ins-leader-level">
        {isEnvoy(leader)
          ? leaderStanding(leader)
          : t("entity.leaders.level", { level: String(leader.level) })}
      </span>
      {rank !== null && <RankMark rank={rank} />}
    </DrillRow>
  );
}
