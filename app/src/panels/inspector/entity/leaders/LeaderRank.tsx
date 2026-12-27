import type { CSSProperties, ReactNode } from "react";
import type { LeaderTierView } from "../../../../generated/LeaderTierView";
import type { LeaderView } from "../../../../generated/LeaderView";
import { leaderRank, rankedClass, type LeaderData } from "../../../../lib/leaders/leaders";
import { Icon } from "../../../parts";

/** The game's stripe for a leader's rank, down the left of the row or card it stands in. */
export function RankMark({ rank }: { rank: LeaderTierView }) {
  const style = rank.color === null ? undefined : ({ "--rank": rank.color } as CSSProperties);
  return (
    <span className="rank-mark" style={style}>
      <Icon keys={rank.mark === null ? [] : [rank.mark]} />
    </span>
  );
}

/** Words in the colour of `rank`, whose full name they say on hover. */
export function RankWords({
  rank,
  children,
}: {
  rank: LeaderTierView | null;
  children: ReactNode;
}) {
  return (
    <span title={rank?.name} style={rank?.color == null ? undefined : { color: rank.color }}>
      {children}
    </span>
  );
}

/** A leader's class, after their rank and in its colour where they have one. */
export function RankedClass({ leader, data }: { leader: LeaderView; data: LeaderData }) {
  return <RankWords rank={leaderRank(leader, data)}>{rankedClass(leader, data)}</RankWords>;
}
