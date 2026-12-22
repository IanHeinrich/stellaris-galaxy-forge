import { useEffect } from "react";
import type { WormholeSummary } from "../../../generated/WormholeSummary";
import { bypassIconKey } from "../../../lib/details/icons";
import { bypassName, wormholePlateName } from "../../../lib/details/labels";
import {
  GEOMETRY_REASONS,
  wormholeFieldIntent,
  wormholePlace,
  type PositionField,
} from "../../../lib/details/orbitIntent";
import { rounded } from "../../../lib/details/orbits";
import { openSystem } from "../../../store/commands";
import { useDetailsStore } from "../../../store/detailsStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useSystemGeometry } from "../../../store/systemGeometry";
import { EditKey } from "../../EditField";
import { Icon } from "../../parts";
import { Empty, LinkRow, Properties, PropertyRow } from "../parts";
import { useGeometryEdit } from "../useGeometryEdit";
import { EntityView } from "./EntityView";
import { PositionBlock } from "./PositionBlock";
import "./entity.css";

function Head({ hole, name }: { hole: WormholeSummary; name: string }) {
  const kinds = useGameDataStore((s) => s.bypasses);
  const key = bypassIconKey(hole.kind, kinds);
  return (
    <div className="ins-head">
      <Icon className="gi" keys={key === null ? [] : [key]} glyph="◎" />
      <span className="name">{name}</span>
      <span className="muted mono">#{hole.id}</span>
    </div>
  );
}

/** Where a natural wormhole stands about the star, as fields; each commit is one move. */
function WormholePosition({ system, hole }: { system: number; hole: WormholeSummary }) {
  const { send, note } = useGeometryEdit(system);
  const commit = (field: PositionField, typed: number) =>
    send(({ frame }) => {
      const now = frame.details?.wormholes.find((w) => w.id === hole.id);
      return now ? wormholeFieldIntent(system, now, field, typed) : null;
    });
  return (
    <PositionBlock
      sends="MoveWormhole"
      centre={{ x: 0, y: 0 }}
      at={hole}
      about="star"
      onCommit={commit}
    >
      {note()}
    </PositionBlock>
  );
}

/** A save's wormhole or shroud tunnel: its place to edit where it can move, then what it is. */
function WormholeOverview({ system, id, label }: { system: number; id: number; label: string }) {
  const request = useDetailsStore((s) => s.request);
  const version = useDetailsStore((s) => s.version);
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const { frame, editing } = useSystemGeometry(system);
  useEffect(() => request([system]), [system, request, version]);
  const hole = frame.details?.wormholes.find((w) => w.id === id);
  if (!hole) {
    return (
      <>
        <div className="ins-head">
          <span className="name">{label}</span>
          <span className="muted mono">#{id}</span>
        </div>
        <Empty>
          {frame.details ? t("entity.wormhole.not_in_system") : t("entity.wormhole.reading")}
        </Empty>
      </>
    );
  }
  const movable = editing.wormholes.has(id);
  const { radius, angle } = wormholePlace(hole);
  const partner = hole.partner;
  return (
    <>
      <Head hole={hole} name={wormholePlateName(systemName(system), hole.kind)} />
      {movable && <WormholePosition system={system} hole={hole} />}
      <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
      <Properties>
        <PropertyRow label={t("core.field.type")}>{bypassName(hole.kind)}</PropertyRow>
        <LinkRow
          label={t("core.field.system")}
          title={t("entity.common.open_system_page")}
          onOpen={() => openSystem(system)}
        >
          {systemName(system)}
        </LinkRow>
        {partner !== null && (
          <LinkRow
            label={t("entity.wormhole.leads_to")}
            title={t("entity.wormhole.open_other_end")}
            onOpen={() => openSystem(partner)}
          >
            {systemName(partner)}
          </LinkRow>
        )}
        {!movable && <PropertyRow label={t("core.field.distance")}>{rounded(radius)}</PropertyRow>}
        {!movable && (
          <PropertyRow label={t("inspector.radius_angle.angle")}>
            {`${Math.round(angle) % 360}°`}
          </PropertyRow>
        )}
        <PropertyRow label={t("core.field.bypass")}>#{hole.bypass}</PropertyRow>
      </Properties>
      {!movable && hole.kind !== "wormhole" && (
        <div className="muted ins-hint">{t(GEOMETRY_REASONS.lockedWormhole)}</div>
      )}
      {movable && <EditKey />}
    </>
  );
}

/** A wormhole: its own Overview page, and the generic entity view on every other tab. */
export function WormholeView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  if (tab !== "overview" || entry.ref.kind !== "wormhole") return <EntityView entry={entry} />;
  return <WormholeOverview system={entry.ref.system} id={entry.ref.id} label={entry.label} />;
}
