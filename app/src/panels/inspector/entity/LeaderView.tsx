import { useMemo } from "react";
import { TOP_LEADER_LEVEL } from "../../../generated/constants";
import type { EmpireKind } from "../../../generated/EmpireKind";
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
  changesLevel,
  picksNote,
} from "../../../lib/leaders";
import { moveLeaderOp } from "../../../lib/leaderRoster";
import { removeLeaderTraitOp, traitWords } from "../../../lib/leaderTraits";
import { leaderName } from "../../../lib/names";
import { useCountryName } from "../../../store/browserRows";
import { openCountry } from "../../../store/commands";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/languageStore";
import { useLeaderEditsStore } from "../../../store/leaderEdits";
import type { TraitTarget } from "../../../store/traitPickerStore";
import { EditBlock, EditKey, EditNote, EditRow, TextField } from "../../EditField";
import { Chip, Icon } from "../../parts";
import { useApplyOp } from "../../useApplyOp";
import { useOpCheck } from "../../useOpCheck";
import { EmpireField } from "../EmpireField";
import { HoverCard } from "../HoverCard";
import { Empty, LinkRow, PageHead, Properties, PropertyRow } from "../parts";
import { useEmpireChoice, useEveryEmpire } from "../useEmpireChoices";
import { useHoverCard } from "../useHoverCard";
import { EntityView } from "./EntityView";
import { PickedRow } from "./PickedRow";
import { PlanetPicker } from "./PlanetPicker";
import { RemovalAction } from "./PlanetRemoval";
import { TraitIcon } from "./TraitIcon";
import { TRAIT_PICKER } from "./TraitPicker";
import { traitCard } from "./traitCard";
import { useEmpireKind, useLeaders } from "./useEntity";
import { useLeaderData } from "./useLeaderData";
import "./entity.css";

function GameIcon({ icon }: { icon: string | null | undefined }) {
  return icon == null ? null : <Icon className="gi" keys={[icon]} />;
}

/**
 * The leader's card: their portrait, class and office over their class's background, their tier
 * under it.
 */
function Head({ leader }: { leader: LeaderData }) {
  const t = useT();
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
      portrait={
        leader.face && {
          art: leader.face.key,
          title: leader.face.exact ? undefined : t("entity.leader.face_varies"),
        }
      }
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

/** Whether `leader` can be dismissed or given to another empire. */
function useMovable(leader: LeaderData): boolean {
  const capable = useCanEdit("leader_roster");
  return capable && !isEnvoy(leader);
}

/** The empire a leader works for, as a field that moves them to another. */
function EmpireRow({ leader, country }: { leader: number; country: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const empires = useEveryEmpire().filter((empire) => empire.id !== country);
  const name = useCountryName(country) ?? `#${country}`;
  const node = useGalaxyStore((s) => s.countries.get(country));
  const current = useEmpireChoice()(country, name, node);
  const check = empires.length === 0 ? null : moveLeaderOp(leader, empires[0].id);
  const refusal = useOpCheck(check, null);
  return (
    <EmpireField
      label={t("entity.country.empire")}
      empires={empires}
      current={current}
      disabledReason={refusal ?? undefined}
      onPick={(to) => applyOp(moveLeaderOp(leader, to))}
    />
  );
}

/**
 * A leader's name, level and age, each sent as it is typed, and their empire; an envoy's level and
 * empire are information.
 */
function Fields({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const send = (op: Op | null) => {
    if (op !== null) applyOp(op);
  };
  const ready = useGameDataStore((s) => s.status === "ready");
  const capable = useCanEdit("leader_traits");
  const movable = useMovable(leader);
  const setLevel = useLeaderEditsStore((s) => s.setLevel);
  const raised = useLeaderEditsStore((s) =>
    s.raised?.leader === leader.id ? s.raised.level : null,
  );
  const note = picksNote(leader, ready && capable, raised);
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
              onCommit={(level) => {
                if (changesLevel(leader, level)) void setLevel(country, leader, level);
              }}
            />
          </EditRow>
          {note !== null && <EditNote>{note}</EditNote>}
          {leader.level > TOP_LEADER_LEVEL && (
            <EditNote>
              {t("entity.leader.over_top_level", { level: String(TOP_LEADER_LEVEL) })}
            </EditNote>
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
      {movable && <EmpireRow leader={leader.id} country={country} />}
    </EditBlock>
  );
}

/**
 * One trait: its icon and name, with its kind and the game's text in a card on hover or focus, and
 * its remove button where `onRemove` is given. A row without the button takes the focus itself.
 */
function TraitRow({
  trait,
  leaderClass,
  empire,
  onRemove,
}: {
  trait: string;
  leaderClass: string;
  empire: EmpireKind | null;
  onRemove: (() => void) | null;
}) {
  const t = useT();
  const view = useGameDataStore((s) => s.leaderTraits.get(trait));
  const { id, cardId, shown, describedBy, hover, focus } = useHoverCard();
  const name = view?.name ?? traitWords(trait);
  const remove = onRemove && {
    title: t("entity.leader.remove_trait"),
    label: t("entity.common.remove_named", { name }),
    run: onRemove,
  };
  if (view === undefined) return <PickedRow art={null} name={name} lines={[]} remove={remove} />;
  const focusable = remove === null;
  return (
    <div
      id={id}
      role={focusable ? "group" : undefined}
      aria-label={focusable ? name : undefined}
      tabIndex={focusable ? 0 : undefined}
      aria-describedby={focusable ? describedBy : undefined}
      {...hover}
      {...focus}
    >
      <PickedRow
        art={<TraitIcon view={view} />}
        name={name}
        lines={[]}
        remove={remove && { ...remove, describedBy }}
      />
      {shown && <HoverCard id={cardId} item={traitCard(view, leaderClass, empire)} rowId={id} />}
    </div>
  );
}

/** A leader's traits; where the save takes trait edits, each with its remove button, and Add trait. */
function Traits({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const applyOp = useApplyOp();
  const editable = useCanEdit("leader_traits");
  const empire = useEmpireKind(country);
  const target = useMemo(
    (): TraitTarget => ({ key: `traits:${leader.id}`, leader, country }),
    [leader, country],
  );
  const { id, traits } = leader;
  return (
    <>
      <div className="edit-block-title ins-about">{t("entity.leader.traits")}</div>
      {traits.length === 0 && <Empty>{t("entity.leader.no_traits")}</Empty>}
      {traits.map((trait, i) => (
        <TraitRow
          key={`${trait}-${i}`}
          trait={trait}
          leaderClass={leader.class}
          empire={empire}
          onRemove={editable ? () => applyOp(removeLeaderTraitOp(id, trait)) : null}
        />
      ))}
      {editable && <PlanetPicker kind={TRAIT_PICKER} target={target} />}
    </>
  );
}

function About({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const data = useLeaderData();
  const empire = useCountryName(country) ?? `#${country}`;
  const movable = useMovable(leader);
  return (
    <>
      <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
      <Properties>
        <PropertyRow label={t("core.field.class")}>{leaderClassName(leader, data)}</PropertyRow>
        {isEnvoy(leader) && (
          <PropertyRow label={t("core.field.level")}>{String(leader.level)}</PropertyRow>
        )}
        <PropertyRow label={t("entity.leader.posting")}>{leaderPosting(leader, data)}</PropertyRow>
        {!movable && (
          <LinkRow
            label={t("entity.country.empire")}
            title={t("entity.leader.open_empire")}
            onOpen={() => openCountry(country, empire)}
          >
            {empire}
          </LinkRow>
        )}
        {leader.hired !== null && (
          <PropertyRow label={t("entity.leader.hired")}>{leader.hired}</PropertyRow>
        )}
      </Properties>
    </>
  );
}

function LeaderOverview({ leader, country }: { leader: LeaderData; country: number }) {
  const dismissable = useMovable(leader);
  const empire = useCountryName(country) ?? `#${country}`;
  return (
    <>
      <Head leader={leader} />
      <Fields leader={leader} country={country} />
      {!isEnvoy(leader) && <Traits leader={leader} country={country} />}
      <About leader={leader} country={country} />
      {dismissable && <RemovalAction target={{ kind: "leader", leader, country, empire }} />}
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
