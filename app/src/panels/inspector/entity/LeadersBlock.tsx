import { useState } from "react";
import type { LeaderView } from "../../../generated/LeaderView";
import { capabilityFor } from "../../../lib/entities";
import {
  isEnvoy,
  leaderRole,
  leaderStanding,
  matchingLeaders,
  type LeaderData,
} from "../../../lib/leaders";
import { leaderName } from "../../../lib/names";
import { leaderEntry, useInspectorStore } from "../../../store/inspectorStore";
import { useT } from "../../../store/languageStore";
import { EditBlock } from "../../EditField";
import { FILTER_MIN, FilterField, Icon } from "../../parts";
import { DrillRow, Empty, Group, MoreButton } from "../parts";
import { LIST_LIMIT } from "../rows";
import { useLeaders } from "./useEntity";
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

function Leaders({ country, leaders }: { country: number; leaders: readonly LeaderView[] }) {
  const t = useT();
  const data = useLeaderData();
  const [query, setQuery] = useState("");
  const [all, setAll] = useState(false);
  const listed = matchingLeaders(leaders, query, data);
  const envoys = listed.filter(isEnvoy);
  const others = listed.filter((leader) => !isEnvoy(leader));
  const shown = all ? others : others.slice(0, LIST_LIMIT);
  const order = leaders.map((leader) => leader.id);
  const filtered = query.trim() !== "";
  const row = (leader: LeaderView) => (
    <LeaderRow key={leader.id} country={country} leader={leader} order={order} data={data} />
  );
  return (
    <EditBlock title={t("entity.leaders.title", { count: String(leaders.length) })}>
      <div className="edit-wide">
        {leaders.length > FILTER_MIN && (
          <FilterField label={t("entity.leaders.filter")} value={query} onChange={setQuery} />
        )}
        {listed.length === 0 && <Empty>{t("entity.leaders.none_match")}</Empty>}
        {shown.map(row)}
        {shown.length < others.length && (
          <MoreButton count={others.length - shown.length} onClick={() => setAll(true)} />
        )}
        {filtered && envoys.map(row)}
        {!filtered && envoys.length > 0 && (
          <Group
            id="country.envoys"
            title={t("entity.leaders.envoys")}
            tail={String(envoys.length)}
            folded
          >
            {envoys.map(row)}
          </Group>
        )}
      </div>
    </EditBlock>
  );
}

/** The leaders an empire owns, each a link to their page; nothing for an empire with none. */
export function LeadersBlock({ country }: { country: number }) {
  const { value: leaders } = useLeaders(country);
  if (leaders === undefined || leaders.length === 0) return null;
  return <Leaders country={country} leaders={leaders} />;
}
