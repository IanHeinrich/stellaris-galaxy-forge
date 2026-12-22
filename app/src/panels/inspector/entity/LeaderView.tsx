import type { LeaderView as LeaderData } from "../../../generated/LeaderView";
import type { Op } from "../../../generated/Op";
import { ENTITY_MESSAGES } from "../../../lib/entityMessages";
import {
  isEnvoy,
  leaderBackdrop,
  leaderClassName,
  leaderOffice,
  leaderPosting,
  leaderTier,
  renameLeaderOp,
  setLeaderAgeOp,
  setLeaderLevelOp,
  TOP_LEVEL,
  TRAIT_KINDS,
  traitWords,
} from "../../../lib/leaders";
import { leaderName } from "../../../lib/names";
import { useCountryName } from "../../../store/browserRows";
import { openCountry } from "../../../store/commands";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/languageStore";
import { EditBlock, EditKey, EditNote, EditRow, TextField } from "../../EditField";
import { Chip, Icon } from "../../parts";
import { useApplyOp } from "../../useApplyOp";
import { HoverCard, type CardItem } from "../HoverCard";
import { Empty, LinkRow, PageHead, Properties, PropertyRow } from "../parts";
import { useHoverCard } from "../useHoverCard";
import { EntityView } from "./EntityView";
import { PickedRow } from "./PickedRow";
import { useLeaders } from "./useEntity";
import { useLeaderData } from "./useLeaderData";
import "./entity.css";

function GameIcon({ icon }: { icon: string | null | undefined }) {
  return icon == null ? null : <Icon className="gi" keys={[icon]} />;
}

/** The leader's card: their class and office over their class's background, their tier under it. */
function Head({ leader }: { leader: LeaderData }) {
  const data = useLeaderData();
  const tiers = useGameDataStore((s) => s.leaderTiers);
  const tier = leaderTier(leader, tiers);
  const office = leaderOffice(leader, data);
  const seat = leader.council_seat === null ? undefined : data.seats.get(leader.council_seat);
  return (
    <PageHead
      name={leaderName(leader)}
      id={leader.id}
      backdrop={leaderBackdrop(leader, data)}
      bar={tier?.view.bar}
      badges={tier?.raised && <Chip kind>{tier.view.name}</Chip>}
    >
      <span>
        <GameIcon icon={data.classes.get(leader.class)?.icon} />
        {leaderClassName(leader, data)}
      </span>
      {office !== null && (
        <span>
          <GameIcon icon={seat?.icon} />
          {office}
        </span>
      )}
    </PageHead>
  );
}

/** A leader's name, level and age, each sent as it is typed; an envoy's level is information. */
function Fields({ leader }: { leader: LeaderData }) {
  const t = useT();
  const applyOp = useApplyOp();
  const send = (op: Op | null) => {
    if (op !== null) applyOp(op);
  };
  return (
    <EditBlock title={t("entity.leader.title")}>
      <EditRow label={t("core.field.name")}>
        <TextField
          kind="text"
          label={t("core.field.name")}
          value={leaderName(leader)}
          disabledReason={leader.renamable ? undefined : t("entity.leader.not_renamable")}
          onCommit={(typed) => send(renameLeaderOp(leader, typed))}
        />
      </EditRow>
      {!isEnvoy(leader) && (
        <>
          <EditRow label={t("core.field.level")}>
            <TextField
              kind="number"
              label={t("core.field.level")}
              value={leader.level}
              onCommit={(level) => send(setLeaderLevelOp(leader, level))}
            />
          </EditRow>
          <EditNote>{t("entity.leader.no_trait_picks")}</EditNote>
          {leader.level > TOP_LEVEL && (
            <EditNote>{t("entity.leader.over_top_level", { level: String(TOP_LEVEL) })}</EditNote>
          )}
        </>
      )}
      <EditRow label={t("entity.leader.age")}>
        <TextField
          kind="number"
          label={t("entity.leader.age")}
          value={leader.age}
          onCommit={(age) => send(setLeaderAgeOp(leader, age))}
        />
      </EditRow>
    </EditBlock>
  );
}

/** One trait: its icon and name, with its kind and the game's text in a card on hover or focus. */
function TraitRow({ trait }: { trait: string }) {
  const t = useT();
  const view = useGameDataStore((s) => s.leaderTraits.get(trait));
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  if (view === undefined) {
    return <PickedRow art={null} name={traitWords(trait)} lines={[]} remove={null} />;
  }
  const card: CardItem = {
    label: view.name,
    effects: [],
    category: t(TRAIT_KINDS[view.kind]),
    description: view.description ?? undefined,
  };
  return (
    <div
      id={id}
      role="group"
      aria-label={view.name}
      tabIndex={0}
      aria-describedby={describedBy}
      {...hover}
      {...focus}
    >
      <PickedRow
        art={<Icon keys={view.icon === null ? [] : [view.icon]} />}
        name={view.name}
        lines={[]}
        remove={null}
      />
      {shown && <HoverCard id={cardId} item={card} rowId={id} />}
    </div>
  );
}

function Traits({ traits }: { traits: readonly string[] }) {
  const t = useT();
  return (
    <>
      <div className="edit-block-title ins-about">{t("entity.leader.traits")}</div>
      {traits.length === 0 && <Empty>{t("entity.leader.no_traits")}</Empty>}
      {traits.map((trait, i) => (
        <TraitRow key={`${trait}-${i}`} trait={trait} />
      ))}
    </>
  );
}

function About({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const data = useLeaderData();
  const empire = useCountryName(country) ?? `#${country}`;
  return (
    <>
      <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
      <Properties>
        <PropertyRow label={t("core.field.class")}>{leaderClassName(leader, data)}</PropertyRow>
        {isEnvoy(leader) && (
          <PropertyRow label={t("core.field.level")}>{String(leader.level)}</PropertyRow>
        )}
        <PropertyRow label={t("entity.leader.posting")}>{leaderPosting(leader, data)}</PropertyRow>
        <LinkRow
          label={t("entity.country.empire")}
          title={t("entity.leader.open_empire")}
          onOpen={() => openCountry(country, empire)}
        >
          {empire}
        </LinkRow>
        {leader.hired !== null && (
          <PropertyRow label={t("entity.leader.hired")}>{leader.hired}</PropertyRow>
        )}
      </Properties>
    </>
  );
}

function LeaderOverview({ leader, country }: { leader: LeaderData; country: number }) {
  return (
    <>
      <Head leader={leader} />
      <Fields leader={leader} />
      {!isEnvoy(leader) && <Traits traits={leader.traits} />}
      <About leader={leader} country={country} />
      <EditKey />
    </>
  );
}

function LeaderPage({ entry, country, id }: { entry: Entry; country: number; id: number }) {
  const t = useT();
  const tab = useInspectorStore((s) => s.tab);
  useLeaderData();
  const { value: leaders, error } = useLeaders(country);
  const leader = leaders?.find((each) => each.id === id);
  if (tab !== "overview") {
    const label = leader === undefined ? entry.label : leaderName(leader);
    return <EntityView entry={{ ...entry, label }} />;
  }
  if (leader !== undefined) return <LeaderOverview key={id} leader={leader} country={country} />;
  return (
    <>
      <PageHead name={entry.label} id={id} />
      <Empty>
        {error === undefined
          ? t(ENTITY_MESSAGES.reading.leader)
          : t(ENTITY_MESSAGES.unreadable.leader, { error })}
      </Empty>
    </>
  );
}

/**
 * A leader: their own Overview, read from the list of the empire that owns them, and the generic
 * entity view on every other tab.
 */
export function LeaderView({ entry }: { entry: Entry }) {
  const ref = entry.ref;
  if (ref.kind !== "leader") return <EntityView entry={entry} />;
  return <LeaderPage entry={entry} country={ref.country} id={ref.id} />;
}
