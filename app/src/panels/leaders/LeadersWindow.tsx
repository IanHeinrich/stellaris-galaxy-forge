import { useEffect, useMemo, useRef, useState } from "react";
import type { LeaderView } from "../../generated/LeaderView";
import {
  classCounts,
  councilSeat,
  isEnvoy,
  leaderPosting,
  leaderRank,
  leaderRole,
  matchingLeaders,
  onCouncil,
  postingKind,
  type LeaderData,
} from "../../lib/leaders/leaders";
import { leaderName } from "../../lib/names";
import { valueOf } from "../../lib/read";
import { useT } from "../../store/app/languageStore";
import { useOpCheckStore } from "../../store/app/opCheckStore";
import { useCountryName } from "../../store/browserRows";
import { useCanEdit } from "../../store/fileSessionStore";
import type { LeaderTarget } from "../../store/leaders/leaderPickerStore";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { EditFoot } from "../browseDialog/EditFoot";
import { WallDialog } from "../browseDialog/WallDialog";
import { LeaderArt } from "../inspector/entity/leaders/LeaderArt";
import { LEADER_PICKER } from "../inspector/entity/leaders/LeaderPicker";
import { useLeaderData } from "../inspector/entity/leaders/useLeaderData";
import { EntityPicker } from "../inspector/entity/picker/EntityPicker";
import { Icon } from "../parts";
import { ReadLine } from "../ReadLine";
import { LeaderDetail } from "./LeaderDetail";
import "./leaders.css";

const NO_LEADERS: readonly LeaderView[] = [];

/**
 * A leader by portrait, with their level, their rarity as a line along the top, and the icon of
 * their council seat. Under their name is where they are posted, with an icon for the kind, and their office where the game has
 * no icon for it.
 */
function Tile({ leader, data }: { leader: LeaderView; data: LeaderData }) {
  const t = useT();
  const rank = leaderRank(leader, data);
  const seat = councilSeat(leader, data);
  const kind = postingKind(leader);
  const role =
    seat === null
      ? leaderRole(leader, data)
      : leader.posting !== null && leaderPosting(leader, data);
  return (
    <>
      {rank !== null && (
        <span
          className="leader-line"
          title={rank.name}
          style={rank.color === null ? undefined : { background: rank.color }}
        />
      )}
      <span className="leader-art">
        <LeaderArt face={leader.face?.key} leaderClass={leader.class} />
      </span>
      {!isEnvoy(leader) && (
        <span
          className="leader-level"
          title={t("entity.leaders.level", { level: String(leader.level) })}
        >
          {leader.level}
        </span>
      )}
      {seat !== null && <Icon className="leader-seat" keys={[seat.icon]} title={seat.name} />}
      <span className="leader-words">
        <span>{leaderName(leader)}</span>
        {role !== false && (
          <span className="leader-post muted">
            {kind !== null && <Icon className="gi" keys={[kind.icon]} title={kind.name} />}
            {role}
          </span>
        )}
      </span>
    </>
  );
}

/** The Add leader button, whose picker opens over this window. */
function AddLeader({ country }: { country: number }) {
  const edits = useOpCheckStore((s) => s.edits);
  const target = useMemo(
    (): LeaderTarget => ({ key: `leaders:${country}`, country, edits }),
    [country, edits],
  );
  return <EntityPicker kind={LEADER_PICKER} target={target} />;
}

/** The leaders of each class, as buttons that leave only theirs on the wall. */
function ClassFilter({
  leaders,
  data,
  shown,
  onShow,
}: {
  leaders: readonly LeaderView[];
  data: LeaderData;
  /** The class shown, or null for all. */
  shown: string | null;
  onShow: (key: string | null) => void;
}) {
  const t = useT();
  const all = { key: null, label: t("entity.overview.all", { count: String(leaders.length) }) };
  const classes = classCounts(leaders, data).map(({ key, name, n }) => ({
    key,
    label: t("entity.leaders.class_count", { class: name, count: String(n) }),
  }));
  return (
    <div className="leader-classes" role="group" aria-label={t("entity.leaders.classes")}>
      {[all, ...classes].map(({ key, label }) => (
        <button
          key={key ?? ""}
          type="button"
          aria-pressed={key === shown}
          onClick={() => onShow(key)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

/** Tells `onJoin` of the one leader `leaders` gained since it was last read, as an add or an undo brings. */
function useJoined(leaders: readonly LeaderView[] | null, onJoin: (id: string) => void) {
  const before = useRef<ReadonlySet<number> | null>(null);
  useEffect(() => {
    if (leaders === null) return;
    const had = before.current;
    before.current = new Set(leaders.map(({ id }) => id));
    const joined = had === null ? [] : leaders.filter(({ id }) => !had.has(id));
    if (joined.length === 1) onJoin(String(joined[0].id));
  }, [leaders, onJoin]);
}

/** The window on the leaders of `country`. */
function Shown({ country }: { country: number }) {
  const t = useT();
  const close = useLeadersStore((s) => s.close);
  const data = useLeaderData();
  const editable = useCanEdit("leader_roster");
  const name = useCountryName(country) ?? `#${country}`;
  const read = usePage("leaders", country);
  const leaders = valueOf(read) ?? NO_LEADERS;

  const [query, setQuery] = useState("");
  const [asked, setAsked] = useState<string | null>(null);
  const [picked, setPicked] = useState<string | null>(null);

  useJoined(valueOf(read), setPicked);

  // The last of a class may be dismissed while only that class is shown.
  const only = leaders.some((leader) => leader.class === asked) ? asked : null;
  const ofClass = only === null ? leaders : leaders.filter((leader) => leader.class === only);
  const matching = matchingLeaders(ofClass, query, data);
  const council = matching.filter(onCouncil);
  const others = matching.filter((leader) => !onCouncil(leader));
  const shown = [
    ...council,
    ...others.filter((leader) => !isEnvoy(leader)),
    ...others.filter((leader) => isEnvoy(leader)),
  ];
  const keys = shown.map(({ id }) => String(id));
  // A save from before councils has none to set apart.
  const parts = [
    { label: t("entity.leaders.council"), keys: keys.slice(0, council.length) },
    { label: t("entity.leaders.others"), keys: keys.slice(council.length) },
  ].filter((part) => part.keys.length > 0);
  const split = leaders.some((leader) => leader.council_seat !== null);
  const byKey = new Map(shown.map((leader) => [String(leader.id), leader]));
  const chosen = (picked === null ? undefined : byKey.get(picked)) ?? shown[0];

  return (
    <WallDialog
      title={t("entity.leaders.window", { empire: name })}
      className="leaders"
      onClose={close}
      searchLabel={t("entity.leaders.search")}
      query={query}
      onQuery={setQuery}
      heading={
        valueOf(read) !== null && (
          <>
            <ClassFilter leaders={leaders} data={data} shown={only} onShow={setAsked} />
            {editable && <AddLeader country={country} />}
          </>
        )
      }
      label={t("entity.leaders.heading")}
      keys={keys}
      sections={split ? parts : undefined}
      tile={(key) => {
        const leader = byKey.get(key);
        return leader && <Tile leader={leader} data={data} />;
      }}
      chosen={chosen === undefined ? null : String(chosen.id)}
      onChoose={setPicked}
      none={
        valueOf(read) === null ? (
          <ReadLine
            read={read}
            waiting={t("entity.leaders.reading")}
            failed={(error) => t("entity.leaders.unreadable", { error })}
            onRetry={retryPage("leaders", country)}
          />
        ) : (
          leaders.length > 0 && t("entity.leaders.none_match")
        )
      }
      detail={
        chosen && (
          <LeaderDetail
            key={chosen.id}
            leader={chosen}
            country={country}
            empire={name}
            order={shown.map(({ id }) => id)}
          />
        )
      }
      foot={<EditFoot onDone={close} />}
    />
  );
}

/** An empire's leaders, over the map. */
export function LeadersWindow() {
  const country = useLeadersStore((s) => s.country);
  return country === null ? null : <Shown key={country} country={country} />;
}
