import { useMemo, type ReactNode } from "react";
import type { Standings } from "../../generated/Standings";
import { BAND_NAMES } from "../../lib/empires/diplomacy";
import { TIE_KINDS, type TieKind } from "../../lib/empires/orbits";
import { BANDS, pairBetween, pairsOf } from "../../lib/empires/standings";
import type { MessageKey } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { each, useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { TieIcon } from "./Between";
import { BlocKeys, EmpirePick } from "./MapCard";

const KIND_NAMES: Record<TieKind, MessageKey> = {
  war: "diplomacy.grid.tie.war",
  overlord: "diplomacy.graph.overlords",
  ally: "diplomacy.graph.federations",
  pact: "diplomacy.pacts.title",
  truce: "diplomacy.group.truces",
};

function Tick({
  on,
  mixed = false,
  onChange,
  children,
}: {
  on: boolean;
  mixed?: boolean;
  onChange: (on: boolean) => void;
  children: ReactNode;
}) {
  return (
    <label className="dip-tick">
      <input
        type="checkbox"
        checked={on}
        ref={(box) => {
          if (box) box.indeterminate = mixed;
        }}
        onChange={() => onChange(!on)}
      />
      {children}
    </label>
  );
}

/** A kind of line with a switch for all of it, above one for each part. */
function Part<K extends string>({
  name,
  keys,
  shown,
  onShow,
  row,
}: {
  name: string;
  keys: readonly K[];
  shown: Readonly<Record<K, boolean>>;
  onShow: (keys: readonly K[], on: boolean) => void;
  row: (key: K) => ReactNode;
}) {
  const on = keys.filter((key) => shown[key]).length;
  return (
    <div className="dip-graph-part" role="group" aria-label={name}>
      <Tick
        on={on === keys.length}
        mixed={on > 0 && on < keys.length}
        onChange={(all) => onShow(keys, all)}
      >
        <strong>{name}</strong>
      </Tick>
      <div className="dip-graph-rows">
        {keys.map((key) => (
          <Tick key={key} on={shown[key]} onChange={(ticked) => onShow([key], ticked)}>
            {row(key)}
          </Tick>
        ))}
      </div>
    </div>
  );
}

/** Beside a graph, what its lines mean, each with a tick to show or hide it. */
export function GraphSide({
  standings,
  country,
}: {
  standings: Standings;
  /** The empire in the middle; null where all are shown. */
  country: number | null;
}) {
  const t = useT();
  const of = country === null ? "all" : "one";
  const graph = useDiplomacyMapStore((s) => s.graphs[of]);
  const { showInGraph } = useDiplomacyMapStore.getState();
  const unmet = useMemo(() => {
    if (country === null) return 0;
    const pairs = pairsOf(standings);
    return standings.empires.filter(
      ({ country: other }) =>
        other !== country && pairBetween(pairs, country, other)?.relations === undefined,
    ).length;
  }, [standings, country]);
  return (
    <div className="dip-graph-side">
      {country !== null && <EmpirePick standings={standings} country={country} />}
      <Part
        name={t("diplomacy.graph.opinions")}
        keys={BANDS}
        shown={graph.bands}
        onShow={(bands, on) => showInGraph(of, { bands: each(bands, on) })}
        row={(band) => (
          <>
            <span className={`dip-graph-line dip-band-${band}`} aria-hidden="true" />
            {t(BAND_NAMES[band])}
          </>
        )}
      />
      <Part
        name={t("diplomacy.graph.ties")}
        keys={TIE_KINDS}
        shown={graph.ties}
        onShow={(ties, on) => showInGraph(of, { ties: each(ties, on) })}
        row={(tie) => (
          <>
            <svg className={`dip-graph-tie dip-line-${tie}`} aria-hidden="true">
              <line x1="0" y1="50%" x2="100%" y2="50%" />
            </svg>
            <TieIcon tie={tie} />
            {t(KIND_NAMES[tie])}
          </>
        )}
      />
      <Tick on={graph.fallen} onChange={(fallen) => showInGraph(of, { fallen })}>
        {t("diplomacy.group.fallen")}
      </Tick>
      {unmet > 0 && <span className="muted">{t("diplomacy.graph.not_met", { n: unmet })}</span>}
      {country === null && (
        <div className="dip-graph-part">
          <strong>{t("diplomacy.map.blocs")}</strong>
          <BlocKeys standings={standings} />
        </div>
      )}
    </div>
  );
}
