import { memo, useMemo, useState, type KeyboardEvent, type MouseEvent } from "react";
import type { PairView } from "../../generated/PairView";
import type { Standings } from "../../generated/Standings";
import { BAND_NAMES, PACT_NAMES, signed } from "../../lib/empires/diplomacy";
import {
  BANDS,
  GRID_TIES,
  gridGroups,
  pairBetween,
  pairsOf,
  strongestTie,
  TIES,
  type GridGroup,
  type GridTie,
} from "../../lib/empires/standings";
import { useT } from "../../store/app/languageStore";
import { useCountryLabel } from "../../store/browserRows";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { retryPage, usePage } from "../../store/pages/usePage";
import { useDiplomacyStore } from "../../store/pickers/diplomacyStore";
import { WindowFrame } from "../browseDialog/WindowFrame";
import { Icon } from "../parts";
import { ReadLine } from "../ReadLine";
import { EmpireSymbol } from "../diplomacy/EmpireSymbol";
import { BlocName } from "./MapCard";
import "../diplomacy/diplomacy.css";
import "./map.css";

/** A square: the row and the column of the empires, from 0. */
type Square = readonly [row: number, column: number];

const squareId = ([row, column]: Square) => `dip-square-${row}-${column}`;

/** The square `target` is in, or null where it is in none. */
function squareOf(target: EventTarget): Square | null {
  const cell = (target as HTMLElement).closest<HTMLElement>("[data-row]");
  return cell === null ? null : [Number(cell.dataset.row), Number(cell.dataset.column)];
}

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

/** The game's icon for what ties two empires. */
function TieIcon({ tie }: { tie: GridTie }) {
  const { icon, glyph } = GRID_TIES[tie];
  return <Icon className="dip-tie-icon" keys={icon} glyph={glyph} />;
}

/** One square: how good the relations of the two are, and the icon of what ties them. */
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
      <td {...shared} className={`${className} muted`} aria-label={t("diplomacy.map.not_met")}>
        –
      </td>
    );
  }
  const { relations, level } = pair;
  const tie = strongestTie(pair);
  const said = [
    relations !== undefined && t(BAND_NAMES[relations]),
    tie !== null && t(GRID_TIES[tie].name),
  ];
  return (
    <td
      {...shared}
      className={`${className} dip-square-level dip-band-${relations ?? "none"}`}
      aria-label={said.filter((each) => each !== false).join(", ")}
    >
      <span className="dip-square-in">
        {tie !== null && <TieIcon tie={tie} />}
        {numbers && level !== undefined && <span>{signed(level)}</span>}
      </span>
    </td>
  );
});

/** All there is between the two empires of a square, in words. */
function Said({ row, column, pair }: { row: number; column: number; pair: PairView | null }) {
  const t = useT();
  const a = useCountryLabel(row);
  const b = useCountryLabel(column);
  const name = t("diplomacy.grid.between", { a, b });
  if (pair === null) {
    return (
      <>
        {name} <span className="muted">{t("diplomacy.map.not_met")}</span>
      </>
    );
  }
  const { relations, level, tie, at_war, truce, pacts } = pair;
  const year = truce?.ends?.split(".")[0];
  const ties = [
    at_war && t("diplomacy.tie.at_war"),
    tie === "overlord" && t("diplomacy.grid.subject_of", { a, b }),
    tie === "subject" && t("diplomacy.grid.subject_of", { a: b, b: a }),
    tie === "fellow_subject" && t("diplomacy.grid.fellow_subjects"),
    (tie === "federation" || pacts.includes("alliance")) && t("diplomacy.grid.same_federation"),
    truce !== undefined &&
      (year === undefined ? t("diplomacy.tie.truce_open") : t("diplomacy.tie.truce", { year })),
    ...pacts
      .filter((pact) => pact !== "alliance" && pact !== "embassy")
      .map((pact) => t(PACT_NAMES[pact])),
  ].filter((each) => each !== false);
  return (
    <>
      {relations === undefined || level === undefined
        ? name
        : t("diplomacy.relations.named", {
            name,
            band: t(BAND_NAMES[relations]),
            value: signed(level),
          })}
      {ties.length > 0 && <span className="muted"> · {ties.join(" · ")}</span>}
    </>
  );
}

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
  const [active, setActive] = useState<Square>([0, 1]);
  const [pointed, setPointed] = useState<Square | null>(null);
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
    setPointed(null);
    const to = stepped(active, by, order.length);
    setActive(to);
    document.getElementById(squareId(to))?.scrollIntoView({ block: "nearest", inline: "nearest" });
  };
  const onClick = (e: MouseEvent) => {
    const at = squareOf(e.target);
    if (at === null) return;
    setActive(at);
    openAt(at);
  };
  const said = pointed ?? active;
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
          onMouseOver={(e) => setPointed(squareOf(e.target))}
          onMouseLeave={() => setPointed(null)}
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
        <Said row={order[said[0]]} column={order[said[1]]} pair={between(said)} />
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
            {BANDS.map((band) => (
              <span key={band} className={`dip-band-${band} dip-grid-key`}>
                {t(BAND_NAMES[band])}
              </span>
            ))}
            {TIES.map((tie) => (
              <span key={tie} className="dip-grid-tie">
                <TieIcon tie={tie} />
                {t(GRID_TIES[tie].name)}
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
