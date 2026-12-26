import { useMemo } from "react";
import type { DepositTypeView } from "../../../../../generated/DepositTypeView";
import type { ResourceAmountView } from "../../../../../generated/ResourceAmountView";
import { messageText, msg } from "../../../../../lib/i18n";
import { BLOCKER_ICON, type DepositGroup } from "../../../../../lib/details/planetPage";
import { capabilityFor } from "../../../../../lib/entities";
import { templateName } from "../../../../../lib/names";
import { valueOf } from "../../../../../lib/read";
import { listed, thousands } from "../../../../../lib/text";
import { useT } from "../../../../../store/app/languageStore";
import { usePage } from "../../../../../store/pages/usePage";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { richMessage } from "../../../../richMessage";
import { Icon } from "../../../../parts";
import { DrillLink } from "../../../parts";
import { ConfirmLine } from "../../ConfirmLine";
import { RemoveButton, SpreadLines, type RemoveAction, type Spread } from "../../RowParts";
import { ResourceIcon } from "../../ResourceIcon";
import { useOpenEntity } from "../../useEntity";
import { signed } from "./signed";

const ROOT: readonly string[] = [];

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
      warnings={removal.warnings}
      confirmLabel={t("entity.deposits.remove_anyway")}
      onConfirm={removal.confirm}
      onCancel={removal.cancel}
    />
  );
}

/** The station a planet's extractable deposits are worked by, named as its fleet is. */
function StationLink({ id }: { id: number }) {
  const addr = useMemo(() => ({ kind: "fleet" as const, id }), [id]);
  const view = valueOf(usePage("view", { addr, path: ROOT }));
  const opener = useOpenEntity();
  const t = useT();
  const name =
    view?.name == null
      ? msg("entity.deposits.station_fallback", { id: String(id) })
      : templateName({ name: view.name, name_key: messageText(view.label) });
  return (
    <span className="l2">
      {t("entity.deposits.worked_by")}
      <DrillLink
        requires={capabilityFor("fleet")}
        title={t("entity.deposits.open_station_fleet")}
        onOpen={() => opener.open(addr, name)}
      >
        {typeof name === "string" ? name : messageText(name)}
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
      {removal !== null && <RemoveButton remove={removal} />}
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
  const says = [
    ...(view.blocker ? [t("entity.deposits.blocker")] : []),
    ...view.effects.map((e) => e.text),
  ].join(" · ");
  return (
    <>
      <div className={`pl-dep${view.blocker ? " blocker" : ""}`}>
        <span className="pl-dep-art">
          <Icon className="pl-art" keys={[view.texture_key]} glyph="" />
          {view.blocker && <Icon className="pl-bmark" keys={[BLOCKER_ICON]} glyph="" />}
        </span>
        <span>
          <span className="l1">{extracted ? <Yields yields={view.yields} /> : view.name}</span>
          {says !== "" && (
            <span className={`l2${view.blocker ? " neg" : ""}`}>
              {says}
              {group.count > 1 && view.effects.length > 0 && <> {t("entity.deposits.each")}</>}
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
