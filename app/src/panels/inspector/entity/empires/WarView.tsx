import type { WarSideView } from "../../../../generated/WarSideView";
import type { WarView as WarViewData } from "../../../../generated/WarView";
import { useT } from "../../../../store/app/languageStore";
import { useCountryLabel } from "../../../../store/browserRows";
import { openPlanet, type Entry } from "../../../../store/inspectorStore";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import { EmpireRows } from "../../../diplomacy/EmpireRows";
import { ReadLine } from "../../../ReadLine";
import { InspectorList } from "../../InspectorList";
import { PageHead } from "../../PageHead";
import { DrillRow, Group, Properties, PropertyRow } from "../../parts";
import { RemoveButton } from "../RowParts";
import { endWar, leaveWar } from "../../../../store/empires/warEdits";
import "../../../diplomacy/diplomacy.css";

function ColonyRow({ colony }: { colony: WarSideView["held"][number] }) {
  return (
    <DrillRow className="ins-prow dip-row" onOpen={() => openPlanet(colony.planet, colony.name)}>
      <span className="dip-row-name">{colony.name}</span>
      <span className="muted">{useCountryLabel(colony.owner)}</span>
    </DrillRow>
  );
}

/** Ends the war, once asked. */
function EndWarButton({ war }: { war: WarViewData }) {
  const t = useT();
  const rules = war.attackers.goal?.rules;
  const refused = rules?.can_end === false;
  const name = war.name === "" ? t("diplomacy.war.unnamed_page") : war.name;
  return (
    <div className="dip-war-actions">
      <button
        type="button"
        className="edit-field"
        disabled={refused}
        onClick={() => void endWar(war.id, name, rules)}
      >
        {t("diplomacy.war.end.button")}
      </button>
      {refused && <span className="muted">{t("diplomacy.war.end.cannot")}</span>}
    </div>
  );
}

/** Takes `country` out of war `warId`, once asked. */
function LeaveWarButton({ warId, country }: { warId: number; country: number }) {
  const t = useT();
  const name = useCountryLabel(country);
  return (
    <RemoveButton
      remove={{
        title: t("diplomacy.war.leave.button", { name }),
        label: t("diplomacy.war.leave.button", { name }),
        run: () => void leaveWar(warId, country, name),
      }}
    />
  );
}

/** What the war's goal asks for before it can end, and the colonies that stand in the way. */
function Peace({ war: { attackers, defenders } }: { war: WarViewData }) {
  const t = useT();
  const rules = attackers.goal?.rules;
  if (rules?.no_peace === true) return <p>{t("diplomacy.war.no_peace")}</p>;
  if (rules?.total_war === true) return <p>{t("diplomacy.war.total")}</p>;
  const { held } = defenders;
  return (
    <>
      {attackers.goal !== undefined && (
        <p>{t("diplomacy.war.goal_wanted", { goal: attackers.goal.name })}</p>
      )}
      <p>
        {held.length === 0
          ? t("diplomacy.war.all_occupied")
          : t("diplomacy.war.still_held", { n: held.length })}
      </p>
      <InspectorList
        id="war.held"
        items={held}
        itemKey={({ planet }) => planet}
        row={(colony) => <ColonyRow colony={colony} />}
      />
    </>
  );
}

const percent = (exhaustion: number) => String(Math.round(exhaustion * 100));

function Side({
  id,
  title,
  side,
  warId,
  canLeave,
}: {
  id: string;
  title: string;
  side: WarSideView;
  warId: number;
  /** Whether those the leader called in can be taken out of the war. */
  canLeave: boolean;
}) {
  const t = useT();
  const leaveAction = (country: number) =>
    !canLeave || country === side.leader ? undefined : (
      <LeaveWarButton warId={warId} country={country} />
    );
  return (
    <Group id={id} title={title} tail={String(side.members.length)}>
      <Properties>
        <PropertyRow label={t("diplomacy.war.goals")}>
          {side.goal?.name ?? t("diplomacy.war.no_goal")}
        </PropertyRow>
        <PropertyRow label={t("diplomacy.war.exhaustion")}>
          {t("common.percent", { percent: percent(side.exhaustion) })}
        </PropertyRow>
        <PropertyRow label={t("diplomacy.war.occupied")}>
          {t("diplomacy.war.of", { count: side.occupied, total: side.colonies })}
        </PropertyRow>
      </Properties>
      <EmpireRows
        id={`${id}.members`}
        countries={side.members}
        head={side.leader}
        role={t("diplomacy.pages.leader")}
        action={leaveAction}
      />
    </Group>
  );
}

/** A war: what peace is waiting for, and who fights on each side. */
export function WarView({ entry: { ref, label } }: { entry: Entry }) {
  const t = useT();
  const id = ref.kind === "war" ? ref.id : -1;
  const read = usePage("war", id, ref.kind === "war");
  if (read.kind !== "ready") {
    return (
      <>
        <PageHead name={label} />
        <ReadLine
          read={read}
          waiting={t("diplomacy.war.reading")}
          failed={(error) => t("diplomacy.war.unreadable", { error })}
          className="muted ins-empty"
          onRetry={retryPage("war", id)}
        />
      </>
    );
  }
  const war = read.value;
  return (
    <>
      <PageHead
        name={war.name === "" ? t("diplomacy.war.unnamed_page") : war.name}
        sub={war.since === undefined ? undefined : t("diplomacy.war.since", { date: war.since })}
      />
      <div className="dip-peace">
        <div className="edit-block-title">{t("diplomacy.war.peace_title")}</div>
        <Peace war={war} />
      </div>
      <EndWarButton war={war} />
      <Side
        id="war.attackers"
        title={t("diplomacy.war.attackers")}
        side={war.attackers}
        warId={war.id}
        canLeave={war.attackers.goal?.rules?.can_end !== false}
      />
      <Side
        id="war.defenders"
        title={t("diplomacy.war.defenders")}
        side={war.defenders}
        warId={war.id}
        canLeave={war.attackers.goal?.rules?.can_end !== false}
      />
    </>
  );
}
