import { useMemo, useState } from "react";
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
import { valueOf } from "../../../../lib/read";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { leaderEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import type { LeaderTarget } from "../../../../store/leaders/leaderPickerStore";
import { useOpCheckStore } from "../../../../store/app/opCheckStore";
import { EditBlock } from "../../../EditField";
import { ReadLine } from "../../../ReadLine";
import { FILTER_MIN, FilterField, Icon } from "../../../parts";
import { DrillRow, Empty, Group } from "../../parts";
import { FoldedRows } from "../FoldedRows";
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
  const [query, setQuery] = useState("");
  const listed = matchingLeaders(leaders, query, data);
  const envoys = listed.filter(isEnvoy);
  const others = listed.filter((leader) => !isEnvoy(leader));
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
        {leaders.length > 0 && listed.length === 0 && (
          <Empty>{t("entity.leaders.none_match")}</Empty>
        )}
        <FoldedRows list={others} row={row} />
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
        {editable && <AddLeader country={country} />}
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
  const read = usePage("leaders", country);
  const editable = useCanEdit("leader_roster");
  if (read.kind === "failed") {
    return (
      <ReadLine
        read={read}
        waiting=""
        failed={(error) => t("entity.leaders.unreadable", { error })}
        className="edit-note warn"
        onRetry={retryPage("leaders", country)}
      />
    );
  }
  const leaders = valueOf(read);
  if (leaders === null || (leaders.length === 0 && !editable)) return null;
  return <Leaders country={country} leaders={leaders} />;
}
