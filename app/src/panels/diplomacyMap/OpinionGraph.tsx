import { useMemo, useState, type ReactNode } from "react";
import type { RelationsBand } from "../../generated/RelationsBand";
import type { Standings } from "../../generated/Standings";
import {
  circleOf,
  graphGroups,
  linkOf,
  orbitBands,
  orbitsOf,
  type Link,
} from "../../lib/empires/orbits";
import { pairBetween, pairsOf, PLAIN_COLORS, type GridTie } from "../../lib/empires/standings";
import { toCss } from "../../lib/visual/color";
import { useT } from "../../store/app/languageStore";
import { useCountryLabel } from "../../store/browserRows";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { EmpireSymbol } from "../diplomacy/EmpireSymbol";
import { usePaneSize } from "../browseDialog/usePaneSize";
import { Said, TieIcon } from "./Between";
import { GraphSide } from "./GraphSide";
import "../diplomacy/diplomacy.css";
import "./map.css";

/** Until the pane is measured. */
const UNMEASURED = { width: 800, height: 600 };

/** An empire of a graph, by its symbol and name. */
function Empire({
  country,
  x = 0,
  y = 0,
  band,
  tie = null,
  className = "",
  onPress,
  onPoint,
}: {
  country: number;
  /** From the middle, in pixels. */
  x?: number;
  y?: number;
  band?: RelationsBand;
  tie?: GridTie | null;
  className?: string;
  onPress: () => void;
  onPoint?: (country: number | null) => void;
}) {
  const name = useCountryLabel(country);
  const point = () => onPoint?.(country);
  const leave = () => onPoint?.(null);
  return (
    <button
      type="button"
      className={`dip-graph-empire ${band ? `dip-band-${band}` : ""} ${className}`}
      style={{ left: `calc(50% + ${x}px)`, top: `calc(50% + ${y}px)` }}
      onClick={() => {
        leave();
        onPress();
      }}
      onMouseEnter={point}
      onMouseLeave={leave}
      onFocus={point}
      onBlur={leave}
    >
      <span className="dip-graph-disc">
        <EmpireSymbol country={country} />
        {tie !== null && <TieIcon tie={tie} />}
      </span>
      <span className="dip-graph-name">{name}</span>
    </button>
  );
}

/** The line between two empires: their relations, with what ties them on top. */
function Line({ link: { band, tie }, d, faint }: { link: Link; d: string; faint?: boolean }) {
  return (
    <g className={faint ? "dip-faint" : undefined}>
      {band !== null && <path className={`dip-line dip-band-${band}`} d={d} />}
      {tie !== null && (
        <path className={`dip-line-tie dip-line-${tie === "subject" ? "overlord" : tie}`} d={d} />
      )}
    </g>
  );
}

function Frame({
  standings,
  country,
  said,
  children,
}: {
  standings: Standings;
  country: number | null;
  said: ReactNode;
  children: (size: { width: number; height: number }) => ReactNode;
}) {
  const [sky, measured] = usePaneSize();
  return (
    <>
      <div className="dip-graph">
        <GraphSide standings={standings} country={country} />
        <div ref={sky} className="dip-graph-sky">
          {children(measured ?? UNMEASURED)}
        </div>
      </div>
      <div className="dip-grid-said" role="status">
        {said}
      </div>
    </>
  );
}

const centred = ({ width, height }: { width: number; height: number }) =>
  `${-width / 2} ${-height / 2} ${width} ${height}`;

/** One empire in the middle, and the others round it: the better their relations, the closer. */
export function OneEmpire({ standings, country }: { standings: Standings; country: number }) {
  const t = useT();
  const graph = useDiplomacyMapStore((s) => s.graphs.one);
  const { pick, showView } = useDiplomacyMapStore.getState();
  const [pointed, setPointed] = useState<number | null>(null);
  const pairs = useMemo(() => pairsOf(standings), [standings]);
  const bands = useMemo(
    () => orbitBands(standings, pairs, country, graph),
    [standings, pairs, country, graph],
  );
  const said =
    pointed === null ? (
      <span className="muted">{t("diplomacy.graph.closer")}</span>
    ) : (
      <Said country={country} other={pointed} pair={pairBetween(pairs, country, pointed)} />
    );
  return (
    <Frame standings={standings} country={country} said={said}>
      {(size) => {
        const { rings, spots } = orbitsOf(bands, size.width, size.height);
        const drawn = spots.map((spot) => {
          const pair = pairBetween(pairs, country, spot.country);
          return { ...spot, link: pair && linkOf(pair, graph) };
        });
        return (
          <>
            <svg viewBox={centred(size)} aria-hidden="true">
              {[...rings].reverse().map(({ band, rx, ry }) => (
                <ellipse key={band} className={`dip-band-${band}`} rx={rx - 1} ry={ry - 1} />
              ))}
              {drawn.map(
                ({ country: other, x, y, link }) =>
                  link && (
                    <Line
                      key={other}
                      link={link}
                      d={`M0 0L${x} ${y}`}
                      faint={pointed !== null && pointed !== other}
                    />
                  ),
              )}
            </svg>
            <Empire
              country={country}
              className="dip-graph-middle"
              onPress={() => showView("all")}
            />
            {drawn.map(({ country: other, band, x, y, link }) => (
              <Empire
                key={other}
                country={other}
                x={x}
                y={y}
                band={band}
                tie={link?.tie}
                onPress={() => pick(other)}
                onPoint={setPointed}
              />
            ))}
          </>
        );
      }}
    </Frame>
  );
}

/** Every empire round a circle, with a line between each two that something shown is between. */
export function AllEmpires({ standings }: { standings: Standings }) {
  const t = useT();
  const graph = useDiplomacyMapStore((s) => s.graphs.all);
  const { pick, showView } = useDiplomacyMapStore.getState();
  const [pointed, setPointed] = useState<number | null>(null);
  const groups = useMemo(() => graphGroups(standings, graph), [standings, graph]);
  const links = useMemo(
    () =>
      standings.pairs
        .flatMap((pair) => {
          const link = linkOf(pair, graph);
          return link === null ? [] : [{ pair, link }];
        })
        // The neutral ones first, so that the rest are drawn over them.
        .sort((a, b) => Number(b.link.band === "neutral") - Number(a.link.band === "neutral")),
    [standings, graph],
  );
  return (
    <Frame
      standings={standings}
      country={null}
      said={<span className="muted">{t("diplomacy.graph.point")}</span>}
    >
      {(size) => {
        const { spots, arcs, roomy } = circleOf(groups, size.width, size.height);
        const at = new Map(spots.map((spot) => [spot.country, spot.from]));
        return (
          <>
            <svg viewBox={centred(size)} className="dip-graph-all" aria-hidden="true">
              {links.map(({ pair: { country, other }, link }) => {
                const a = at.get(country);
                const b = at.get(other);
                if (a === undefined || b === undefined) return null;
                const bend = `${(a[0] + b[0]) * 0.16} ${(a[1] + b[1]) * 0.16}`;
                return (
                  <Line
                    key={`${country}:${other}`}
                    link={link}
                    d={`M${a[0]} ${a[1]}Q${bend} ${b[0]} ${b[1]}`}
                    faint={pointed !== null && pointed !== country && pointed !== other}
                  />
                );
              })}
              {arcs.map(({ group: { bloc }, points }) => (
                <polyline
                  key={bloc === null ? "alone" : `${bloc.head.kind}-${bloc.head.id}`}
                  points={points.map((point) => point.join()).join(" ")}
                  stroke={toCss((bloc?.colors ?? PLAIN_COLORS).outline)}
                />
              ))}
            </svg>
            {spots.map(({ country, x, y }) => (
              <Empire
                key={country}
                country={country}
                x={x}
                y={y}
                className={roomy ? "" : "dip-graph-crowded"}
                onPress={() => {
                  pick(country);
                  showView("one");
                }}
                onPoint={setPointed}
              />
            ))}
          </>
        );
      }}
    </Frame>
  );
}
