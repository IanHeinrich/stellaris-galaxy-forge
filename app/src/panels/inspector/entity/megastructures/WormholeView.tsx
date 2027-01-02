import type { SystemDetails } from "../../../../generated/SystemDetails";
import type { WormholeSummary } from "../../../../generated/WormholeSummary";
import { bypassIconKey } from "../../../../lib/details/icons";
import { bypassName } from "../../../../lib/details/labels";
import {
  GEOMETRY_REASONS,
  wormholeFieldIntent,
  wormholePlace,
  type PositionField,
} from "../../../../lib/details/orbitIntent";
import { rounded } from "../../../../lib/details/orbits";
import { openSystem } from "../../../../store/commands";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import type { Entry } from "../../../../store/inspectorStore";
import { useSystemGeometry } from "../../../../store/galaxy/systemGeometry";
import { EditKey } from "../../../EditField";
import { Icon } from "../../../parts";
import { PageHead } from "../../PageHead";
import { BlockTitle, Empty, LinkRow, Properties, PropertyRow, SystemLinkRow } from "../../parts";
import { useGeometryEdit } from "../../useGeometryEdit";
import { EntityView } from "../EntityView";
import { PositionBlock } from "../PositionBlock";
import { ReadPage } from "../ReadPage";
import { retrySystemContents, useSystemContents } from "../useSystemContents";
import "../entity.css";

function HoleIcon({ hole }: { hole: WormholeSummary }) {
  const kinds = useGameDataStore((s) => s.bypasses);
  const key = bypassIconKey(hole.kind, kinds);
  return <Icon className="gi" keys={key === null ? [] : [key]} glyph="◎" />;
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
    <PositionBlock centre={{ x: 0, y: 0 }} at={hole} about="star" onCommit={commit}>
      {note()}
    </PositionBlock>
  );
}

/** A save's wormhole or shroud tunnel: its place to edit where it can move, then what it is. */
function WormholeOverview({
  system,
  id,
  label,
  contents,
}: {
  system: number;
  id: number;
  label: string;
  contents: SystemDetails;
}) {
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const { editing } = useSystemGeometry(system);
  const hole = contents.wormholes.find((w) => w.id === id);
  if (!hole) {
    return (
      <>
        <PageHead name={label} id={id} />
        <Empty>{t("entity.wormhole.not_in_system")}</Empty>
      </>
    );
  }
  const movable = editing.wormholes.has(id);
  const { radius, angle } = wormholePlace(hole);
  const partner = hole.partner;
  return (
    <>
      <PageHead name={label} id={id} icon={<HoleIcon hole={hole} />} />
      {movable && <WormholePosition system={system} hole={hole} />}
      <BlockTitle>{t("entity.common.about")}</BlockTitle>
      <Properties>
        <PropertyRow label={t("core.field.type")}>{bypassName(hole.kind)}</PropertyRow>
        <SystemLinkRow system={system} />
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
  const { ref } = entry;
  if (ref.kind !== "wormhole") return <EntityView entry={entry} />;
  return <WormholePage entry={entry} system={ref.system} id={ref.id} />;
}

function WormholePage({ entry, system, id }: { entry: Entry; system: number; id: number }) {
  return (
    <ReadPage
      entry={entry}
      kind="system"
      read={useSystemContents(system)}
      head={<PageHead name={entry.label} id={id} />}
      onRetry={retrySystemContents(system)}
    >
      {(contents) => (
        <WormholeOverview system={system} id={id} label={entry.label} contents={contents} />
      )}
    </ReadPage>
  );
}
