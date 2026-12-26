import { useMemo } from "react";
import type { LeaderView } from "../../../../generated/LeaderView";
import { capabilityFor } from "../../../../lib/entities";
import {
  isEnvoy,
  leaderRole,
  leaderStanding,
  matchingLeaders,
  type LeaderData,
} from "../../../../lib/leaders/leaders";
import { leaderName } from "../../../../lib/names";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { leaderEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import type { LeaderTarget } from "../../../../store/leaders/leaderPickerStore";
import { useOpCheckStore } from "../../../../store/app/opCheckStore";
import { EditBlock } from "../../../EditField";
import { Icon } from "../../../parts";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { DrillRow } from "../../parts";
import { PageBlock } from "../PageBlock";
import { LEADER_PICKER } from "./LeaderPicker";
import { EntityPicker } from "../picker/EntityPicker";
import { useLeaderData } from "./useLeaderData";

function LeaderRow({
  country,
  leader,
  order,
  data,
}: {
  country: number;
  leader: LeaderView;
  /** The ids of every leader the block lists, for the page's arrows to step through. */
  order: readonly number[];
  data: LeaderData;
}) {
  const open = useInspectorStore((s) => s.open);
  const icon = data.classes.get(leader.class)?.icon ?? null;
  const name = leaderName(leader);
  return (
    <DrillRow
      requires={capabilityFor("leader")}
      onOpen={() => open({ ...leaderEntry(country, leader.id, name), order })}
    >
      <Icon className="ins-emblem" keys={icon === null ? [] : [icon]} />
      <span>
        <span className="l1">
          <span className="ins-leader-name" title={name}>
            {name}
          </span>
        </span>
        <span className="l2">{leaderRole(leader, data)}</span>
      </span>
      <span className="ins-leader-level">{leaderStanding(leader)}</span>
    </DrillRow>
  );
}

/** The Add leader button and its picker. */
function AddLeader({ country }: { country: number }) {
  const edits = useOpCheckStore((s) => s.edits);
  const target = useMemo(
    (): LeaderTarget => ({ key: `leaders:${country}`, country, edits }),
    [country, edits],
  );
  return <EntityPicker kind={LEADER_PICKER} target={target} />;
}

function Leaders({ country, leaders }: { country: number; leaders: readonly LeaderView[] }) {
  const t = useT();
  const data = useLeaderData();
  const editable = useCanEdit("leader_roster");
  const order = leaders.map((leader) => leader.id);
  return (
    <EditBlock title={t("entity.leaders.title", { count: String(leaders.length) })}>
      <div className="edit-wide">
        <InspectorList
          id="country.leaders"
          items={leaders}
          itemKey={(leader) => leader.id}
          limit={TALL_LIST_LIMIT}
          filter={{
            label: t("entity.leaders.filter"),
            none: t("entity.leaders.none_match"),
            pick: (items, query) => matchingLeaders(items, query, data),
          }}
          groups={[{ id: "envoys", title: t("entity.leaders.envoys"), folded: true, has: isEnvoy }]}
          row={(leader) => (
            <LeaderRow country={country} leader={leader} order={order} data={data} />
          )}
          add={editable && <AddLeader country={country} />}
        />
      </div>
    </EditBlock>
  );
}

/**
 * The leaders an empire owns, each a link to their page, with Add leader where the save takes them;
 * nothing for an empire with none where it doesn't.
 */
export function LeadersBlock({ country }: { country: number }) {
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
