import { useState } from "react";
import {
  BLOCKER_ICON,
  districtTotals,
  type DepositGroup,
  type DistrictTotal,
} from "../../../../../lib/details/planetPage";
import { STATION_STAYS } from "../../../../../lib/details/planetEdits";
import {
  bodyNoun,
  categoryWords,
  depositCategories,
  depositLines,
  depositsWithClass,
} from "../../../../../lib/details/spawnFacts";
import { hasGameData, useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { Icon } from "../../../../parts";
import { useNamed } from "../../../../useNamed";
import { InspectorList } from "../../../InspectorList";
import { byText } from "../../../listFilter";
import { Section } from "../../../parts";
import type { HeldDeposit } from "../bodySources";
import { DEPOSIT_PICKERS } from "./DepositPicker";
import { EntityPicker } from "../../picker/EntityPicker";
import type { PlanetSectionProps } from "../planetSection";
import { depositPoolTail } from "../../../../../lib/details/depositBars";
import { DepositPoolBars } from "../rolls/DepositPoolBars";
import { PoolLines } from "../rolls/Pools";
import { DepositRow, type Removal } from "./DepositRow";
import { signed } from "./signed";

const groupKey = (group: DepositGroup) => `${group.kind}|${group.swapType ?? ""}`;

function DistrictStrip({ totals }: { totals: readonly DistrictTotal[] }) {
  return (
    <div className="pl-caps">
      {totals.map((t) => (
        <span key={t.key} className={`pl-cap${t.amount < 0 ? " neg" : ""}`}>
          {t.icon !== null && <Icon className="gi" keys={[t.icon]} glyph="" />}
          <b>{signed(t.amount)}</b> {t.label}
        </span>
      ))}
    </div>
  );
}

/**
 * A body's deposits: the district caps they add up to, one row per type, and the blockers apart.
 * Where the page offers deposits, each row can lose one of its deposits and a picker adds one,
 * both through the target's adapter. A scenario body's initializer adds what it clears and
 * replaces, and whether it stops blockers.
 */
export function PlanetDeposits({ read, offers }: PlanetSectionProps) {
  const editable = offers.deposits;
  const { deposits } = read.rows;
  const { target } = read;
  const t = useT();
  const ready = useGameDataStore(hasGameData);
  const views = usePlanetDataStore((s) => s.depositTypes);
  const [confirming, setConfirming] = useState<string | null>(null);
  useNamed(editable ? deposits.nameKeys : []);
  const spawn = read.summary.spawn;
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const noun = bodyNoun(read.summary, planetClasses);
  const category = useNamed(
    spawn === undefined ? [] : depositCategories(spawn.deposits),
    categoryWords,
  );
  const stated =
    spawn === undefined
      ? { notes: [], blockers: null }
      : depositLines(spawn.deposits, deposits.count, {
          deposit: (key) => views.get(key)?.name ?? key,
          category,
        });
  const pool = spawn?.rolled_deposits;
  const picked = read.pickedClass !== undefined;
  const folded = spawn !== undefined && depositsWithClass(spawn, deposits.count, picked);
  const rolls = pool !== undefined && pool.state !== "fixed" && !folded;
  const says = stated.notes.length > 0 || stated.blockers !== null || rolls;
  if (deposits.count === 0 && !editable && !says) return null;
  const removal = (group: HeldDeposit): Removal | null => {
    const held = editable ? group.removal : null;
    if (held === null) return null;
    const key = groupKey(group);
    const remove = () => {
      setConfirming(null);
      void target.edits.removeDeposit(held.ref);
    };
    const warnings = held.warnings;
    const worked = deposits.station !== null && (group.view?.yields.length ?? 0) > 0;
    return {
      title: worked ? t(STATION_STAYS) : t("entity.deposits.remove_one"),
      label: t("entity.common.remove_named", { name: group.view?.name ?? group.kind }),
      run: warnings.length === 0 ? remove : () => setConfirming(key),
      warnings,
      confirming: confirming === key && warnings.length > 0,
      confirm: remove,
      cancel: () => setConfirming(null),
    };
  };
  const { features, blockers } = deposits;
  const totals = ready ? districtTotals([...features, ...blockers]) : [];
  const blocked = blockers.reduce((n, g) => n + g.count, 0);
  const among = [...features, ...blockers].flatMap((group) =>
    Array.from({ length: group.count }, () => groupKey(group)),
  );
  const list = (id: string, groups: readonly HeldDeposit[]) => (
    <InspectorList
      id={id}
      items={groups}
      itemKey={groupKey}
      among={among}
      filter={{ pick: byText((g) => [g.view?.name ?? g.kind]) }}
      row={(g) => <DepositRow group={g} station={deposits.station} removal={removal(g)} />}
    />
  );
  return (
    <Section
      id="planet.deposits"
      title={t("entity.deposits.title")}
      count={deposits.count}
      summary={blocked > 0 ? t("counts.blocker", { n: blocked }) : undefined}
    >
      {totals.length > 0 && <DistrictStrip totals={totals} />}
      {editable &&
        deposits.notes.map((note) => (
          <div key={note} className="pl-dep-note">
            {note}
          </div>
        ))}
      {list("planet.deposits", features)}
      {stated.notes.map((note) => (
        <div key={note} className="muted ins-hint">
          {note}
        </div>
      ))}
      <PoolLines
        pool={pool}
        stated={features.length + blockers.length}
        noun={noun}
        tail={(picks) => depositPoolTail(picks, views)}
        body={(picks) => <DepositPoolBars picks={picks} picked={picked} />}
      />
      {editable && (
        <EntityPicker
          kind={DEPOSIT_PICKERS.deposits}
          target={target}
          extra={deposits.addWarnings}
        />
      )}
      {(blockers.length > 0 || editable || stated.blockers !== null) && (
        <>
          <div className="pl-sub-head">
            <Icon className="gi" keys={[BLOCKER_ICON]} glyph="" />
            {t("entity.deposits.blockers_heading", { count: String(blocked) })}
          </div>
          {list("planet.blockers", blockers)}
          {stated.blockers !== null && <div className="muted ins-hint">{stated.blockers}</div>}
        </>
      )}
      {editable && (
        <EntityPicker
          kind={DEPOSIT_PICKERS.blockers}
          target={target}
          extra={deposits.addWarnings}
        />
      )}
    </Section>
  );
}
