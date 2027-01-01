import { useMemo } from "react";
import { TOP_LEADER_LEVEL } from "../../../../generated/constants";
import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import type { Op } from "../../../../generated/Op";
import {
  isEnvoy,
  leaderBackdrop,
  leaderClassName,
  leaderOffice,
  leaderPosting,
  leaderRank,
  renameLeaderOp,
  setLeaderAgeOp,
  changesLevel,
  picksNote,
  rarities,
} from "../../../../lib/leaders/leaders";
import { moveLeaderOp } from "../../../../lib/leaders/leaderRoster";
import { removeLeaderTraitOp, traitWords } from "../../../../lib/leaders/leaderTraits";
import { leaderName } from "../../../../lib/names";
import { ready, valueOf, WAITING } from "../../../../lib/read";
import { useCountryName } from "../../../../store/browserRows";
import { openCountry } from "../../../../store/commands";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import type { Entry } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import { useLeaderEditsStore } from "../../../../store/leaders/leaderEdits";
import { retryPage, usePage } from "../../../../store/pages/usePage";
import type { TraitTarget } from "../../../../store/leaders/traitPickerStore";
import {
  EditBlock,
  EditKey,
  EditNote,
  EditRow,
  PickerField,
  TextField,
  ToggleField,
} from "../../../EditField";
import { Icon } from "../../../parts";
import { useOpCheck } from "../../../useOpCheck";
import { EmpireField } from "../../EmpireField";
import { PageHead } from "../../PageHead";
import { BlockTitle, LinkRow, Properties, PropertyRow } from "../../parts";
import { useEmpireChoice, useEveryEmpire } from "../../useEmpireChoices";
import { EntityView } from "../EntityView";
import { EntityPicker } from "../picker/EntityPicker";
import { ReadPage } from "../ReadPage";
import { RemovalAction } from "../RemovalAction";
import { TRAIT_PICKER } from "./TraitPicker";
import { traitCard } from "./traitCard";
import { RankedClass, RankMark, RankSwatch } from "./LeaderRank";
import { TraitList } from "./TraitList";
import { useEmpireKind } from "../useEntity";
import { useLeaderData } from "./useLeaderData";
import "../entity.css";

function GameIcon({ icon }: { icon: string | null | undefined }) {
  return icon == null ? null : <Icon className="gi" keys={[icon]} />;
}

/** The leader's card: their portrait, class and office over their class's background. */
function Head({ leader, name }: { leader: LeaderData; name: string }) {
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
          </>
        ),
      }}
    />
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

/** A leader's rarity, which the game frames them by, as a list of those the install has. */
function RarityRow({ leader }: { leader: LeaderData }) {
  const t = useT();
  const choices = rarities(leader, useLeaderData()).map(({ key, name, tier }) => ({
    key,
    label: name,
    icon: <RankSwatch color={tier?.color ?? null} />,
    note: tier?.outside_limit === true ? t("entity.leader.outside_limit") : undefined,
  }));
  const current = choices.find(({ key }) => key === leader.tier);
  if (current === undefined) return null;
  return (
    <EditRow label={t("entity.leader.rarity")}>
      <PickerField
        label={t("entity.leader.rarity")}
        current={{ ...current, note: undefined }}
        items={choices}
        onPick={(tier) => {
          if (tier !== leader.tier) applyOp({ type: "SetLeaderTier", leader: leader.id, tier });
        }}
      />
    </EditRow>
  );
}

/** Whether a leader never dies of old age: a checkbox, or the trait that settles it. */
function ImmortalRow({ leader }: { leader: LeaderData }) {
  const t = useT();
  const by = leader.immortal_trait;
  const named = useGameDataStore((s) =>
    by === undefined ? undefined : (s.leaderTraits.get(by) ?? s.speciesTraits.get(by))?.name,
  );
  if (by !== undefined) {
    return (
      <EditNote>{t("entity.leader.immortal_by", { trait: named ?? traitWords(by) })}</EditNote>
    );
  }
  return (
    <ToggleField
      label={t("entity.leader.immortal")}
      title={t("entity.leader.immortal_title")}
      checked={leader.immortal}
      onChange={(immortal) => applyOp({ type: "SetLeaderImmortal", leader: leader.id, immortal })}
    />
  );
}

/**
 * A leader's name, rarity, level, age and immortality, each sent as it is changed, and their
 * empire; an envoy's level and empire are information.
 */
function Fields({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const send = (op: Op | null) => {
    if (op !== null) applyOp(op);
  };
  const ready = useGameDataStore(hasGameData);
  const capable = useCanEdit("leader_traits");
  const movable = useMovable(leader);
  const setLevel = useLeaderEditsStore((s) => s.setLevel);
  const raised = useLeaderEditsStore((s) =>
    s.raised?.leader === leader.id ? s.raised.level : null,
  );
  const top = useGameDataStore((s) => s.summary?.top_leader_level ?? TOP_LEADER_LEVEL);
  const note = picksNote(leader, ready && capable, raised, top);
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
          {capable && <RarityRow leader={leader} />}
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
          {leader.level > top && (
            <EditNote>{t("entity.leader.over_top_level", { level: String(top) })}</EditNote>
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
      {capable && <ImmortalRow leader={leader} />}
      {movable && <EmpireRow leader={leader.id} country={country} />}
    </EditBlock>
  );
}

/** A leader's traits; where the save takes trait edits, each with its remove button, and Add trait. */
function Traits({ leader, country }: { leader: LeaderData; country: number }) {
  const t = useT();
  const editable = useCanEdit("leader_traits");
  const empire = useEmpireKind(country);
  const views = useGameDataStore((s) => s.leaderTraits);
  const target = useMemo(
    (): TraitTarget => ({ key: `traits:${leader.id}`, leader, country }),
    [leader, country],
  );
  const { id, traits } = leader;
  return (
    <>
      <BlockTitle>{t("entity.leader.traits")}</BlockTitle>
      <TraitList
        traits={traits}
        rowOf={(trait) => {
          const view = views.get(trait);
          return {
            known:
              view === undefined ? null : { view, card: traitCard(view, leader.class, empire) },
            onRemove: editable ? () => applyOp(removeLeaderTraitOp(id, trait)) : null,
          };
        }}
      />
      {editable && <EntityPicker kind={TRAIT_PICKER} target={target} />}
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
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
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

function LeaderOverview({
  leader,
  name,
  country,
}: {
  leader: LeaderData;
  name: string;
  country: number;
}) {
  const dismissable = useMovable(leader);
  const empire = useCountryName(country) ?? `#${country}`;
  return (
    <>
      <Head leader={leader} name={name} />
      <Fields leader={leader} country={country} />
      {!isEnvoy(leader) && <Traits leader={leader} country={country} />}
      <About leader={leader} country={country} />
      {dismissable && <RemovalAction target={{ kind: "leader", leader, country, empire }} />}
      <EditKey />
    </>
  );
}

function LeaderPage({ entry, country, id }: { entry: Entry; country: number; id: number }) {
  useLeaderData();
  const leaders = usePage("leaders", country);
  const leader = valueOf(leaders)?.find((each) => each.id === id);
  const read = leaders.kind !== "ready" ? leaders : leader === undefined ? WAITING : ready(leader);
  return (
    <ReadPage
      entry={entry}
      kind="leader"
      read={read}
      head={<PageHead name={entry.label} id={id} card={{}} />}
      onRetry={retryPage("leaders", country)}
    >
      {(leader) => <LeaderOverview key={id} leader={leader} name={entry.label} country={country} />}
    </ReadPage>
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
