import { useMemo } from "react";
import type { LeaderView } from "../../../../generated/LeaderView";
import { isEnvoy, matchingLeaders, rankCounts } from "../../../../lib/leaders/leaders";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { leaderEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import type { LeaderTarget } from "../../../../store/leaders/leaderPickerStore";
import { useOpCheckStore } from "../../../../store/app/opCheckStore";
import { FoldBlock } from "../../FoldBlock";
import { InspectorList, TALL_LIST_LIMIT } from "../../InspectorList";
import { PageBlock } from "../PageBlock";
import { LEADER_PICKER } from "./LeaderPicker";
import { LeaderRow } from "./LeaderRow";
import { EntityPicker } from "../picker/EntityPicker";
import { useLeaderData } from "./useLeaderData";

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
  const open = useInspectorStore((s) => s.open);
  const editable = useCanEdit("leader_roster");
  const order = leaders.map((leader) => leader.id);
  return (
    <FoldBlock
      id="country.leaders"
      title={t("entity.leaders.title", { count: String(leaders.length) })}
    >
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
            <LeaderRow
              leader={leader}
              data={data}
              onOpen={(name) => open({ ...leaderEntry(country, leader.id, name), order })}
            />
          )}
          hidden={(rest) => rankCounts(rest, data)}
          add={editable && <AddLeader country={country} />}
        />
      </div>
    </FoldBlock>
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
