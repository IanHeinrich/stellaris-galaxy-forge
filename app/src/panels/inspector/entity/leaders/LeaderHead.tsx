import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import {
  leaderBackdrop,
  leaderOffice,
  leaderPosting,
  leaderRank,
  postingIcon,
} from "../../../../lib/leaders/leaders";
import { useT } from "../../../../store/app/languageStore";
import { Icon } from "../../../parts";
import { PageHead } from "../../PageHead";
import { RankedClass, RankMark } from "./LeaderRank";
import { useLeaderData } from "./useLeaderData";

function GameIcon({ icon }: { icon: string | null | undefined }) {
  return icon == null ? null : <Icon className="gi" keys={[icon]} />;
}

/** The leader's card: their portrait, class, office and posting over their class's background. */
export function LeaderHead({ leader, name }: { leader: LeaderData; name: string }) {
  const t = useT();
  const data = useLeaderData();
  const rank = leaderRank(leader, data);
  const office = leaderOffice(leader, data);
  const seat = leader.council_seat === null ? undefined : data.seats.get(leader.council_seat);
  return (
    <PageHead
      name={name}
      id={leader.id}
      card={{
        backdrop: leaderBackdrop(leader, data),
        portrait: leader.face && {
          art: leader.face.key,
          title: leader.face.exact ? undefined : t("entity.leader.face_varies"),
        },
        mark: rank !== null && <RankMark rank={rank} />,
        lines: (
          <>
            <span>
              <GameIcon icon={data.classes.get(leader.class)?.icon} />
              <RankedClass leader={leader} data={data} />
            </span>
            {office !== null && (
              <span>
                <GameIcon icon={seat?.icon} />
                {office}
              </span>
            )}
            {leader.posting !== null && (
              <span title={t("entity.leader.posting")}>
                <GameIcon icon={postingIcon(leader, data)} />
                {leaderPosting(leader, data)}
              </span>
            )}
          </>
        ),
      }}
    />
  );
}
