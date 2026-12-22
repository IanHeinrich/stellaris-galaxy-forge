import { useMemo, useState } from "react";
import type { DepositTypeView } from "../../../generated/DepositTypeView";
import type { ResourceAmountView } from "../../../generated/ResourceAmountView";
import { messageText } from "../../../lib/i18n";
import { formatAmount } from "../../../lib/details/resources";
import {
  BLOCKER_ICON,
  districtTotals,
  type DepositGroup,
  type DistrictTotal,
} from "../../../lib/details/planetPage";
import { STATION_STAYS } from "../../../lib/details/planetEdits";
import {
  bodyNoun,
  categoryWords,
  depositCategories,
  depositLines,
  depositsWithClass,
} from "../../../lib/details/spawnFacts";
import { capabilityFor } from "../../../lib/entities";
import { templateName } from "../../../lib/names";
import { msg } from "../../../lib/i18n";
import { listed, thousands } from "../../../lib/text";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { usePlanetDataStore } from "../../../store/planetDataStore";
import { richMessage } from "../../richMessage";
import { Icon } from "../../parts";
import { useNamed } from "../../useNamed";
import { DrillLink, Section } from "../parts";
import type { HeldDeposit } from "./bodySources";
import { ConfirmLine } from "./ConfirmLine";
import { DEPOSIT_PICKERS } from "./DepositPicker";
import { PlanetPicker } from "./PlanetPicker";
import type { PlanetSectionProps } from "./planetSection";
import { depositPoolTail } from "../../../lib/details/depositBars";
import { DepositPoolBars } from "./DepositPoolBars";
import { RemoveButton, SpreadLines, type RemoveAction, type Spread } from "./RowParts";
import { ResourceIcon } from "./ResourceIcon";
import { PoolLines } from "./Pools";
import { useEntityView, useOpenEntity } from "./useEntity";

const ROOT: readonly string[] = [];

const groupKey = (group: DepositGroup) => `${group.kind}|${group.swapType ?? ""}`;

/**
 * A button that takes one deposit of a row's type off the planet. With `warnings`, the row
 * shows them with a confirm in place of removing at once.
 */
export interface Removal extends RemoveAction {
  warnings: readonly string[];
  confirming: boolean;
  confirm: () => void;
  cancel: () => void;
}

/** What the game takes away for a removal, and the buttons that make it or drop it. */
export function RemovalConfirm({
  removal,
}: {
  removal: Pick<Removal, "warnings" | "confirming" | "confirm" | "cancel"> | null;
}) {
  const t = useT();
  if (removal === null || !removal.confirming) return null;
  return (
    <ConfirmLine
      className="pl-dep-confirm"
      warnings={removal.warnings}
      confirmLabel={t("entity.deposits.remove_anyway")}
      onConfirm={removal.confirm}
      onCancel={removal.cancel}
    />
  );
}

function signed(n: number): string {
  return n > 0 ? `+${formatAmount(n)}` : formatAmount(n);
}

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

/** The station a planet's extractable deposits are worked by, named as its fleet is. */
function StationLink({ id }: { id: number }) {
  const addr = useMemo(() => ({ kind: "fleet" as const, id }), [id]);
  const { value: view } = useEntityView(addr, ROOT);
  const opener = useOpenEntity();
  const t = useT();
  const name =
    view?.name == null
      ? t("entity.deposits.station_fallback", { id: String(id) })
      : templateName({ name: view.name, name_key: messageText(view.label) });
  return (
    <span className="l2">
      {t("entity.deposits.worked_by")}
      <DrillLink
        requires={capabilityFor("fleet")}
        title={t("entity.deposits.open_station_fleet")}
        onOpen={() => opener.open(addr, name)}
      >
        {name}
      </DrillLink>
    </span>
  );
}

/** A yield leads the row: what a station would extract, as the game names it. */
function Yields({ yields }: { yields: readonly ResourceAmountView[] }) {
  return (
    <>
      {yields.map((y) => (
        <span key={y.resource} className="pl-yield">
          <span className="res">
            <ResourceIcon amount={y} />
            {signed(y.amount)}
          </span>
          {y.name}
        </span>
      ))}
    </>
  );
}

function Clearing({ view }: { view: DepositTypeView }) {
  useT();
  const clearing = view.clearing;
  if (clearing === null) return null;
  const techs = listed(
    clearing.techs.map((t) => t.name),
    "comma",
  );
  const cost = clearing.cost.map((c) => (
    <span key={c.resource} className="pl-cost">
      <ResourceIcon amount={c} />
      {thousands(c.amount)}
    </span>
  ));
  return (
    <span className="l3">
      {clearing.days === null
        ? richMessage("entity.deposits.clears_for", { cost })
        : richMessage(
            "entity.deposits.clears_for_in",
            { cost },
            { days: msg("counts.day", { n: clearing.days }) },
          )}
      {techs !== "" && ` · ${techs}`}
    </span>
  );
}

function Hides({ swapType }: { swapType: string | null }) {
  const views = usePlanetDataStore((s) => s.depositTypes);
  const t = useT();
  if (swapType === null) return null;
  return (
    <span className="l3 pl-hides">
      {t("entity.deposits.hides", { name: views.get(swapType)?.name ?? swapType })}
    </span>
  );
}

function Count({ count }: { count: number }) {
  return count > 1 ? <span className="pl-count">×{count}</span> : <span />;
}

/** A row's count, and its remove button where the planet's deposits can change. */
function RowEnd({ count, removal }: { count: number; removal: Removal | null }) {
  return (
    <span className="pl-dep-end">
      <Count count={count} />
      {removal !== null && <RemoveButton remove={removal} className="pl-dep-remove" />}
    </span>
  );
}

/** A type the game data does not describe: its key, as the save writes it. */
function PlainDepositRow({
  group,
  removal,
  spread,
}: {
  group: DepositGroup;
  removal: Removal | null;
  spread?: Spread;
}) {
  return (
    <>
      <div className="pl-dep plain">
        <span>
          <span className="l1 mono">{group.kind}</span>
          <Hides swapType={group.swapType} />
          <SpreadLines spread={spread} />
        </span>
        <RowEnd count={group.count} removal={removal} />
      </div>
      <RemovalConfirm removal={removal} />
    </>
  );
}

/**
 * A deposit type's row: its art, what it yields or does, how it clears and who works it, and its
 * count and remove button. With `spread`, the row stands for several bodies and says who has it.
 */
export function DepositRow({
  group,
  station,
  removal,
  spread,
}: {
  group: DepositGroup;
  station: number | null;
  removal: Removal | null;
  spread?: Spread;
}) {
  const t = useT();
  const view = group.view;
  if (view === undefined) {
    return <PlainDepositRow group={group} removal={removal} spread={spread} />;
  }
  const extracted = view.yields.length > 0;
  const effects = view.effects.map((e) => e.text).join(" · ");
  return (
    <>
      <div className={`pl-dep${view.blocker ? " blocker" : ""}`}>
        <span className="pl-dep-art">
          <Icon className="pl-art" keys={[view.texture_key]} glyph="" />
          {view.blocker && <Icon className="pl-bmark" keys={[BLOCKER_ICON]} glyph="" />}
        </span>
        <span>
          <span className="l1">{extracted ? <Yields yields={view.yields} /> : view.name}</span>
          {effects !== "" && (
            <span className={`l2${view.blocker ? " neg" : ""}`}>
              {effects}
              {group.count > 1 && <> {t("entity.deposits.each")}</>}
            </span>
          )}
          {view.side_effects.map((side) => (
            <span key={side.tech.key} className="l3">
              {t("entity.deposits.side_effect", {
                effects: side.effects.map((e) => e.text).join(" · "),
                tech: side.tech.name,
              })}
            </span>
          ))}
          <Clearing view={view} />
          <Hides swapType={group.swapType} />
          {extracted && station !== null && <StationLink id={station} />}
          <SpreadLines spread={spread} />
        </span>
        <RowEnd count={group.count} removal={removal} />
      </div>
      <RemovalConfirm removal={removal} />
    </>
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
  const ready = useGameDataStore((s) => s.status === "ready");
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
      sends: "RemoveDeposit",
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
  const row = (g: HeldDeposit) => (
    <DepositRow key={groupKey(g)} group={g} station={deposits.station} removal={removal(g)} />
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
      {features.map(row)}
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
        <PlanetPicker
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
          {blockers.map(row)}
          {stated.blockers !== null && <div className="muted ins-hint">{stated.blockers}</div>}
        </>
      )}
      {editable && (
        <PlanetPicker
          kind={DEPOSIT_PICKERS.blockers}
          target={target}
          extra={deposits.addWarnings}
        />
      )}
    </Section>
  );
}
