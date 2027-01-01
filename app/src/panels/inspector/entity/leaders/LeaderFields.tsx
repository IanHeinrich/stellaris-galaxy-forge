import { TOP_LEADER_LEVEL } from "../../../../generated/constants";
import type { LeaderView as LeaderData } from "../../../../generated/LeaderView";
import type { Op } from "../../../../generated/Op";
import {
  isEnvoy,
  renameLeaderOp,
  setLeaderAgeOp,
  changesLevel,
  picksNote,
  rarities,
} from "../../../../lib/leaders/leaders";
import { moveLeaderOp } from "../../../../lib/leaders/leaderRoster";
import { traitWords } from "../../../../lib/leaders/leaderTraits";
import { leaderName } from "../../../../lib/names";
import { useCountryName } from "../../../../store/browserRows";
import { applyOp } from "../../../../store/editor/editorEdits";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useLeaderEditsStore } from "../../../../store/leaders/leaderEdits";
import {
  EditBlock,
  EditNote,
  EditRow,
  PickerField,
  TextField,
  ToggleField,
} from "../../../EditField";
import { useOpCheck } from "../../../useOpCheck";
import { EmpireField } from "../../EmpireField";
import { useEmpireChoice, useEveryEmpire } from "../../useEmpireChoices";
import { RankSwatch } from "./LeaderRank";
import { useLeaderData } from "./useLeaderData";
import { useMovable } from "./useMovable";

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

/** Whether a leader never dies of old age, as a checkbox. */
function ImmortalField({ leader }: { leader: LeaderData }) {
  const t = useT();
  return (
    <ToggleField
      label={t("entity.leader.immortal")}
      title={t("entity.leader.immortal_title")}
      checked={leader.immortal}
      onChange={(immortal) => applyOp({ type: "SetLeaderImmortal", leader: leader.id, immortal })}
    />
  );
}

/** The trait that settles whether a leader dies of old age. */
function ImmortalBy({ trait }: { trait: string }) {
  const t = useT();
  const named = useGameDataStore((s) => s.leaderTraits.get(trait) ?? s.speciesTraits.get(trait));
  return (
    <EditNote>
      {t("entity.leader.immortal_by", { trait: named?.name ?? traitWords(trait) })}
    </EditNote>
  );
}

/**
 * A leader's name, rarity, level, age and immortality, each sent as it is changed, their
 * empire, and when they were hired.
 */
export function LeaderFields({ leader, country }: { leader: LeaderData; country: number }) {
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
  const hired = leader.hired !== null && (
    <span>
      <span className="muted">{t("entity.leader.hired")}</span> {leader.hired}
    </span>
  );
  const settledBy = leader.immortal_trait;
  const note = picksNote(leader, ready && capable, raised, top);
  return (
    <EditBlock title={t("entity.leader.title")} className="leader-fields">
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
            {hired}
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
        {capable && settledBy === undefined && <ImmortalField leader={leader} />}
      </EditRow>
      {capable && settledBy !== undefined && <ImmortalBy trait={settledBy} />}
      {movable && <EmpireRow leader={leader.id} country={country} />}
      {isEnvoy(leader) && leader.hired !== null && (
        <EditRow label={t("entity.leader.hired")}>{leader.hired}</EditRow>
      )}
    </EditBlock>
  );
}
