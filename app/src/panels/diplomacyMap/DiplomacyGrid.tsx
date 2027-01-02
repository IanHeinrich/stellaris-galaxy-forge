import { memo, useMemo, useState, type KeyboardEvent, type MouseEvent } from "react";
import type { PairView } from "../../generated/PairView";
import type { Standings } from "../../generated/Standings";
import { BAND_NAMES, signed } from "../../lib/empires/diplomacy";
import {
  BANDS,
  GRID_TIES,
  gridGroups,
  pairBetween,
  pairsOf,
  strongestTie,
  type GridGroup,
  type GridTie,
} from "../../lib/empires/standings";
import { useT } from "../../store/app/languageStore";
import { countryNameIn, useCountryLabel } from "../../store/browserRows";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { WindowFrame } from "../browseDialog/WindowFrame";
import { ReadLine } from "../ReadLine";
import { EmpireSymbol } from "../diplomacy/EmpireSymbol";
import { BlocName } from "./MapCard";
import "../diplomacy/diplomacy.css";
import "./map.css";

/** A square: the row and the column of the empires, from 0. */
type Square = readonly [row: number, column: number];

const squareId = ([row, column]: Square) => `dip-square-${row}-${column}`;

const ARROWS: Record<string, Square> = {
  ArrowUp: [-1, 0],
  ArrowDown: [1, 0],
  ArrowLeft: [0, -1],
  ArrowRight: [0, 1],
};

/** The next square an arrow comes to from `from` that is between two empires, among `size`. */
function stepped([row, column]: Square, [down, right]: Square, size: number): Square {
  const inside = (at: number) => at >= 0 && at < size;
  let to: Square = [row + down, column + right];
  if (to[0] === to[1]) to = [to[0] + down, to[1] + right];
  return inside(to[0]) && inside(to[1]) ? to : [row, column];
}

/** What a square above the line says. */
function TieText({ pair, tie }: { pair: PairView; tie: GridTie }) {
  const t = useT();
  const year = pair.truce?.ends?.split(".")[0];
  if (tie === "truce" && year !== undefined) return t("diplomacy.grid.truce_to", { year });
  return t(GRID_TIES[tie]);
}

/** One square. Below the line it is how good the relations are, and above it what binds the two. */
const Cell = memo(function Cell({
  at,
  pair,
  numbers,
  active,
}: {
  at: Square;
  pair: PairView | null;
  numbers: boolean;
  active: boolean;
}) {
  const t = useT();
  const [row, column] = at;
  if (row === column) return <td className="dip-square dip-square-self" />;
  const shared = {
    id: squareId(at),
    role: "gridcell",
    "data-row": row,
    "data-column": column,
    "aria-selected": active,
  };
  const className = `dip-square${active ? " active" : ""}`;
  if (pair === null) {
    return (
      <td {...shared} className={`${className} muted`} title={t("diplomacy.map.not_met")}>
        –
      </td>
    );
  }
  if (row > column) {
    const { relations, level } = pair;
    const band = relations === undefined ? undefined : t(BAND_NAMES[relations]);
    return (
      <td
        {...shared}
        className={`${className} dip-square-level dip-band-${relations ?? "none"}`}
        aria-label={band}
        title={band}
      >
        {numbers && level !== undefined && signed(level)}
      </td>
    );
  }
  const tie = strongestTie(pair);
  return (
    <td {...shared} className={`${className} ${tie === null ? "" : `dip-square-${tie}`}`}>
      {tie !== null && <TieText pair={pair} tie={tie} />}
    </td>
  );
});

function RowHead({ country }: { country: number }) {
  const name = useCountryLabel(country);
  return (
    <th scope="row" className="dip-grid-row">
      <span className="dip-named">
        <EmpireSymbol country={country} />
        {name}
      </span>
    </th>
  );
}

function ColumnHead({ country }: { country: number }) {
  const name = useCountryLabel(country);
  return (
    <th scope="col" className="dip-grid-column" title={name} aria-label={name}>
      <EmpireSymbol country={country} />
    </th>
  );
}

function GroupHead({ group: { bloc } }: { group: GridGroup }) {
  const t = useT();
  return bloc === null ? t("diplomacy.map.alone") : <BlocName bloc={bloc} />;
}

function Grid({ standings, numbers }: { standings: Standings; numbers: boolean }) {
  const t = useT();
  const open = useDiplomacyStore((s) => s.open);
  const countries = useGalaxyStore((s) => s.countries);
  const [active, setActive] = useState<Square>([1, 0]);
  const pairs = useMemo(() => pairsOf(standings), [standings]);
  const groups = useMemo(() => gridGroups(standings), [standings]);
  const order = useMemo(() => groups.flatMap((group) => group.countries), [groups]);

  const between = ([row, column]: Square) => pairBetween(pairs, order[row], order[column]);
  const openAt = (at: Square) => {
    if (between(at) !== null) open(order[at[0]], order[at[1]]);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    const by = ARROWS[e.key];
    if (by === undefined && e.key !== "Enter") return;
    e.preventDefault();
    e.stopPropagation();
    if (by === undefined) {
      if (!e.repeat) openAt(active);
      return;
    }
    const to = stepped(active, by, order.length);
    setActive(to);
    document.getElementById(squareId(to))?.scrollIntoView({ block: "nearest", inline: "nearest" });
  };
  const onClick = (e: MouseEvent) => {
    const cell = (e.target as HTMLElement).closest<HTMLElement>("[data-row]");
    if (cell === null) return;
    const at: Square = [Number(cell.dataset.row), Number(cell.dataset.column)];
    setActive(at);
    openAt(at);
  };
  const said = between(active);
  let row = 0;
  return (
    <>
      <div className="dip-grid-scroll">
        <table
          className="dip-squares"
          role="grid"
          tabIndex={0}
          aria-label={t("diplomacy.grid.title")}
          aria-activedescendant={squareId(active)}
          onKeyDown={onKeyDown}
          onClick={onClick}
        >
          <thead>
            <tr>
              <td className="dip-grid-corner" />
              {order.map((country) => (
                <ColumnHead key={country} country={country} />
              ))}
            </tr>
          </thead>
          {groups.map((group) => (
            <tbody
              key={group.bloc === null ? "alone" : `${group.bloc.head.kind}-${group.bloc.head.id}`}
            >
              <tr>
                <th scope="rowgroup" colSpan={order.length + 1} className="dip-grid-group">
                  <span>
                    <GroupHead group={group} />
                  </span>
                </th>
              </tr>
              {group.countries.map((country) => {
                const at = row++;
                return (
                  <tr key={country}>
                    <RowHead country={country} />
                    {order.map((_, column) => (
                      <Cell
                        key={order[column]}
                        at={[at, column]}
                        pair={at === column ? null : between([at, column])}
                        numbers={numbers}
                        active={active[0] === at && active[1] === column}
                      />
                    ))}
                  </tr>
                );
              })}
            </tbody>
          ))}
        </table>
      </div>
      <div className="dip-grid-said" role="status">
        {t("diplomacy.grid.between", {
          a: countryNameIn(countries, order[active[0]]),
          b: countryNameIn(countries, order[active[1]]),
        })}
        {said === null && <span className="muted"> {t("diplomacy.map.not_met")}</span>}
      </div>
    </>
  );
}

function Shown() {
  const t = useT();
  const close = useDiplomacyMapStore((s) => s.closeGrid);
  const read = usePage("standings", null);
  const [numbers, setNumbers] = useState(true);
  return (
    <WindowFrame
      title={t("diplomacy.grid.title")}
      className="dip dip-grid-window"
      place="centre"
      onClose={close}
      keyboard={{ kind: "form", onSubmit: () => undefined }}
      foot={
        <>
          <span className="browse-note">{t("diplomacy.grid.hint")}</span>
          <button type="button" className="primary" onClick={close}>
            {t("technologies.edit.done")}
          </button>
        </>
      }
    >
      {read.kind !== "ready" ? (
        <ReadLine
          read={read}
          waiting={t("diplomacy.map.reading")}
          failed={(error) => t("diplomacy.pages.unreadable", { error })}
          className="browse-empty dip-unread"
          onRetry={retryPage("standings", null)}
        />
      ) : read.value.empires.length < 2 ? (
        <div className="browse-empty muted">{t("diplomacy.grid.nobody")}</div>
      ) : (
        <div className="dip-grid-body">
          <div className="dip-grid-legend">
            <span className="muted">{t("diplomacy.grid.below")}</span>
            {BANDS.map((band) => (
              <span key={band} className={`dip-band-${band} dip-grid-key`}>
                {t(BAND_NAMES[band])}
              </span>
            ))}
            <label className="dip-grid-numbers">
              <input type="checkbox" checked={numbers} onChange={() => setNumbers(!numbers)} />
              {t("diplomacy.grid.numbers")}
            </label>
          </div>
          <Grid standings={read.value} numbers={numbers} />
        </div>
      )}
    </WindowFrame>
  );
}

/** The window of every empire against every other, while it is open. */
export function DiplomacyGrid() {
  return useDiplomacyMapStore((s) => s.grid) ? <Shown /> : null;
}
