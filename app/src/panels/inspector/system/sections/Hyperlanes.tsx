import type { ReactNode } from "react";
import type { SystemDetail } from "../../../../generated/SystemDetail";
import type { ScenarioBypass } from "../../../../generated/ScenarioBypass";
import type { WormholeSummary } from "../../../../generated/WormholeSummary";
import type { MessageKey } from "../../../../lib/i18n";
import { bypassIconKey } from "../../../../lib/details/icons";
import {
  bypassIcons,
  bypassName,
  bypassPageTitle,
  scenarioBypassIcon,
  wormholePlateName,
} from "../../../../lib/details/labels";
import {
  bypassSource,
  bypassSourceTitle,
  bypassesOf,
} from "../../../../lib/scenario/scenarioBypasses";
import { displayName } from "../../../../lib/names";
import { applySymmetric } from "../../../../store/editor/editorEdits";
import { useShownBypasses } from "../../../../store/galaxy/bypassSelectors";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useEditorStore } from "../../../../store/editorStore";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useMapChromeStore } from "../../../../store/mapChromeStore";
import { useGalaxyVersion, useSystemName } from "../../../../store/browserRows";
import { missingName, useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useInspectorStore, wormholeEntry } from "../../../../store/inspectorStore";
import { Chip, Icon, SourceChip } from "../../../parts";
import { InspectorList } from "../../InspectorList";
import { byText } from "../../listFilter";
import { DrillLink, DrillRow, Empty, Section } from "../../parts";
import "./hyperlanes.css";

/** Where a scenario's prevented pairs are made, since the inspector makes none. */
export const PREVENT_HINT: MessageKey = "system.lanes.prevent_hint";

/** A row naming another system: a lane the reader can jump to, or a pair the file forbids. */
function LaneRow({
  className,
  name,
  marks,
  title,
  onOpen,
  onPointerEnter,
  onPointerLeave,
  children,
}: {
  className: string;
  name: string;
  /** Drawn after the name, which gives way to them. */
  marks?: ReactNode;
  title?: string;
  onOpen?: () => void;
  onPointerEnter?: () => void;
  onPointerLeave?: () => void;
  children: ReactNode;
}) {
  const body = (
    <>
      <span className="ins-lane-name">
        <span>{name}</span>
        {marks}
      </span>
      {children}
    </>
  );
  if (onOpen === undefined) {
    return (
      <div className={className} onPointerEnter={onPointerEnter} onPointerLeave={onPointerLeave}>
        {body}
      </div>
    );
  }
  return (
    <DrillRow
      className={className}
      title={title}
      onOpen={onOpen}
      onPointerEnter={onPointerEnter}
      onPointerLeave={onPointerLeave}
    >
      {body}
    </DrillRow>
  );
}

/**
 * Cuts one lane from the row that names it. The map can only cut a lane it draws, and it draws
 * no lane from a system to itself. Nothing is offered for a lane whose far system is not there,
 * because the core refuses to cut it.
 */
function CutLane({ a, b, missing }: { a: number; b: number; missing: boolean }) {
  const t = useT();
  if (missing) return <span />;
  return (
    <button
      type="button"
      className="ins-lane-cut"
      aria-label={t("system.lanes.cut", { id: String(b) })}
      title={t("system.lanes.cut", { id: String(b) })}
      onClick={(e) => {
        e.stopPropagation();
        void applySymmetric({ type: "RemoveLane", a, b });
      }}
    >
      ✂
    </button>
  );
}

/** A pair the scenario forbids a generated lane between, and the way to allow it again. */
function PreventedRow({ system, other }: { system: number; other: number }) {
  const t = useT();
  const name = useSystemName(other);
  return (
    <LaneRow className="ins-prevented" name={name}>
      <span className="muted mono">#{other}</span>
      <button
        type="button"
        className="link"
        title={t("system.lanes.allow_title", { a: String(system), b: String(other) })}
        onClick={() => applySymmetric({ type: "AllowLane", a: system, b: other })}
      >
        {t("system.lanes.allow")}
      </button>
    </LaneRow>
  );
}

/**
 * The pairs `prevent_hyperlane` forbids, under the lanes themselves, and where the map makes
 * more of them.
 */
function Prevented({ system, prevented }: { system: number; prevented: readonly number[] }) {
  const t = useT();
  return (
    <>
      {prevented.length > 0 && (
        <div className="muted ins-spawn-head">
          {t("system.lanes.prevented", { n: prevented.length })}
        </div>
      )}
      {prevented.map((other) => (
        <PreventedRow key={other} system={system} other={other} />
      ))}
      <div className="muted ins-hint">{t(PREVENT_HINT)}</div>
    </>
  );
}

/** The headings of the number columns of the lanes under it. */
function LaneHeadings() {
  const t = useT();
  return (
    <div className="ins-lane-head muted">
      <span className="num">{t("inspector.lane.length")}</span>
      <span className="num">{t("inspector.lane.distance")}</span>
    </div>
  );
}

/** The hyperlanes leaving a system, the first `limit` of them; hovering a row ghosts that lane on the map. */
export function HyperlaneSection({
  detail,
  limit,
  startClosed,
}: {
  detail: SystemDetail;
  limit?: number;
  startClosed?: boolean;
}) {
  const t = useT();
  const { system, neighbours } = detail;
  const jumpTo = useEditorStore((s) => s.jumpTo);
  const setLanePreview = useMapChromeStore((s) => s.setLanePreview);
  const canPrevent = useCanEdit("create_systems");
  const systems = useGalaxyStore((s) => s.systems);
  const waylines = useGalaxyStore((s) => s.waylines);
  useGalaxyVersion();
  const node = systems.get(system.id);
  const lanes = node?.lanes ?? [];
  const wayline = (other: number) =>
    waylines.some((w) => w.a === Math.min(system.id, other) && w.b === Math.max(system.id, other));
  const nameOf = (n: (typeof neighbours)[number]) =>
    systems.has(n.id) ? displayName(n.name_key) : missingName("galactic_object", n.id);
  return (
    <Section
      id="system.hyperlanes"
      title={t("system.lanes.title")}
      count={neighbours.length}
      startClosed={startClosed}
    >
      {neighbours.length > 0 && <LaneHeadings />}
      <InspectorList
        id="system.hyperlanes"
        items={neighbours}
        // A system can name another twice.
        itemKey={(n, i) =>
          neighbours.findIndex(({ id }) => id === n.id) === i ? n.id : `${n.id}-${i}`
        }
        limit={limit}
        empty={<Empty>{t("system.lanes.isolated")}</Empty>}
        filter={{ pick: byText((n) => [nameOf(n)]) }}
        row={(n) => {
          const mismatch = lanes.find((l) => l.to === n.id)?.stale ?? false;
          const missing = !systems.has(n.id);
          return (
            <LaneRow
              className="ins-lane"
              title={missing ? undefined : t("system.lanes.jump", { id: String(n.id) })}
              onOpen={missing ? undefined : () => void jumpTo(n.id)}
              onPointerEnter={() => setLanePreview([[system.id, n.id]])}
              onPointerLeave={() => setLanePreview(null)}
              name={nameOf(n)}
              marks={
                <>
                  {n.bridge && <Chip>{t("system.lanes.bridge")}</Chip>}
                  {wayline(n.id) && (
                    <Chip title={t("system.lanes.wayline_title")}>{t("system.lanes.wayline")}</Chip>
                  )}
                  {mismatch && (
                    <Chip warn title={t("system.lanes.length_differs")}>
                      !
                    </Chip>
                  )}
                </>
              }
            >
              <span className="num">{n.length}</span>
              <span className="num">{n.distance === null ? "—" : n.distance.toFixed(1)}</span>
              <CutLane a={system.id} b={n.id} missing={missing} />
            </LaneRow>
          );
        }}
      />
      {canPrevent && <Prevented system={system.id} prevented={node?.prevented ?? []} />}
    </Section>
  );
}

/** The system at the far end, named and jumped to. */
function PartnerLink({ id }: { id: number }) {
  const t = useT();
  const jumpTo = useEditorStore((s) => s.jumpTo);
  const name = useSystemName(id);
  return (
    <DrillLink title={t("system.lanes.jump", { id: String(id) })} onOpen={() => void jumpTo(id)}>
      {name}
    </DrillLink>
  );
}

/** One endpoint the game data places here: what it is, where it leads, and which reader found it. */
function ScenarioBypassRow({ bypass }: { bypass: ScenarioBypass }) {
  const t = useT();
  const kinds = useGameDataStore((s) => s.bypasses);
  const icon = scenarioBypassIcon(bypass.kind, kinds);
  return (
    <div className="ins-line">
      <Icon className="gi" keys={icon.keys} glyph={icon.glyph} />
      <span>{icon.label}</span>
      {bypass.partner !== null && <PartnerLink id={bypass.partner} />}
      <SourceChip source={bypassSource(bypass)} title={bypassSourceTitle(bypass)} />
      {bypass.assumed && (
        <Chip warn title={t("system.bypasses.assumed_title")}>
          {t("system.bypasses.assumed")}
        </Chip>
      )}
    </div>
  );
}

const NO_WORMHOLES: readonly WormholeSummary[] = [];

/** A save's natural wormhole or shroud tunnel here, opening its own page. */
function WormholeRow({ system, hole }: { system: number; hole: WormholeSummary }) {
  const t = useT();
  const open = useInspectorStore((s) => s.open);
  const kinds = useGameDataStore((s) => s.bypasses);
  const here = useSystemName(system);
  const key = bypassIconKey(hole.kind, kinds);
  const natural = hole.kind === "wormhole";
  const label = natural ? t("system.bypasses.natural_wormhole") : bypassName(hole.kind);
  return (
    <div className="ins-line">
      <Icon className="gi" keys={key === null ? [] : [key]} glyph="◎" />
      <DrillLink
        requires="details"
        title={natural ? t("system.bypasses.natural_wormhole_page") : bypassPageTitle(hole.kind)}
        onOpen={() => open(wormholeEntry(system, hole.id, wormholePlateName(here, hole.kind)))}
      >
        {label}
      </DrillLink>
    </div>
  );
}

/**
 * The bypasses of the open system: the ones the document shows, or, where its systems name the
 * scripts that place them, each endpoint with what placed it, shown only where there are any.
 */
export function BypassSection({ system }: { system: number }) {
  const t = useT();
  const scripted = useCanEdit("scripts");
  const shown = useShownBypasses();
  const placed = useGameDataStore((s) => s.scenarioBypasses);
  const kinds = useGameDataStore((s) => s.bypasses);
  const holes = useDetailsStore((s) => s.details.get(system)?.wormholes) ?? NO_WORMHOLES;
  if (scripted) {
    const bypasses = bypassesOf(placed, system);
    if (bypasses.length === 0) return null;
    return (
      <Section id="system.bypasses" title={t("system.bypasses.title")} count={bypasses.length}>
        {bypasses.map((bypass, i) => (
          <ScenarioBypassRow key={`${bypass.system}-${i}`} bypass={bypass} />
        ))}
      </Section>
    );
  }
  const icons = bypassIcons(shown, system, kinds, holes);
  return (
    <Section
      id="system.bypasses"
      title={t("system.bypasses.title")}
      count={holes.length + icons.length}
    >
      {holes.length + icons.length === 0 ? (
        <Empty>{t("system.bypasses.none")}</Empty>
      ) : (
        <>
          {holes.map((hole) => (
            <WormholeRow key={hole.id} system={system} hole={hole} />
          ))}
          {icons.map((icon, i) => (
            <div className="ins-line" key={`${icon.label}-${i}`}>
              <Icon className="gi" keys={icon.keys} glyph={icon.glyph} />
              <span>{icon.label}</span>
            </div>
          ))}
        </>
      )}
    </Section>
  );
}
