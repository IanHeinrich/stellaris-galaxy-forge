import type { SystemDetail } from "../../../generated/SystemDetail";
import type { SystemDetails } from "../../../generated/SystemDetails";
import { documentCapabilities } from "../../../lib/capabilities";
import { nodeName } from "../../../lib/names";
import { valueOf, type Read } from "../../../lib/read";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useT } from "../../../store/app/languageStore";
import { DataTab } from "../entity/DataTab";
import { SourceTab } from "../entity/SourceTab";
import { SystemContentsLine } from "../entity/SystemContentsLine";
import { Empty, Properties, PropertyRow, Section } from "../parts";
import { OVERVIEW_SECTIONS, overviewSectionsFor } from "./overviewSections";
import { FleetSection } from "./sections/Fleets";
import { BypassSection, HyperlaneSection } from "./sections/Hyperlanes";
import { MegastructureSection } from "./sections/Megastructures";
import { PlanetSection } from "./sections/Planets";
import { ScriptsTab } from "./sections/scenario/ScriptsTab";
import { SiteSection } from "./sections/Sites";
import { StationSection } from "./sections/Station";
import { Header, OverviewHead } from "./SystemHeader";

/**
 * The system's Overview: the head, then every section the document can answer for. A document
 * that holds its systems' contents shows them once they are read; one whose bodies are rolled
 * has each section wait for data of its own. Where the contents couldn't be read, a line says so
 * and the sections that need none of them stay.
 */
export function Overview({
  detail,
  details,
  contents,
}: {
  detail: SystemDetail;
  /** What was last read, which a refused read leaves here. */
  details: SystemDetails | undefined;
  contents: Read<SystemDetails>;
}) {
  const capabilities = useFileSessionStore(documentCapabilities);
  const line = <SystemContentsLine system={detail.system.id} read={contents} />;
  if (!capabilities.rolled_layout && contents.kind === "waiting") {
    return (
      <>
        <OverviewHead detail={detail} />
        {line}
      </>
    );
  }
  return (
    <>
      <OverviewHead detail={detail} />
      {contents.kind === "failed" && line}
      {overviewSectionsFor(capabilities).map((key) => {
        const Entry = OVERVIEW_SECTIONS[key].component;
        return <Entry key={key} detail={detail} details={details} />;
      })}
    </>
  );
}

export function Contents({
  detail,
  contents,
}: {
  detail: SystemDetail;
  contents: Read<SystemDetails>;
}) {
  const t = useT();
  const details = valueOf(contents);
  if (details === null) {
    return (
      <>
        <Header detail={detail} />
        <SystemContentsLine system={detail.system.id} read={contents} />
      </>
    );
  }
  const military = details.fleets_present.filter((f) => f.military);
  const utility = details.fleets_present.filter((f) => !f.military);
  return (
    <>
      <Header detail={detail} />
      <PlanetSection details={details} />
      {details.starbase && <StationSection starbase={details.starbase} system={detail.system.id} />}
      <MegastructureSection megastructures={details.megastructures} system={detail.system.id} />
      <FleetSection
        id="system.military"
        title={t("system.tabs.military_fleets")}
        fleets={military}
        system={detail.system.id}
      />
      <FleetSection
        id="system.utility"
        title={t("system.tabs.utility_ships")}
        fleets={utility}
        system={detail.system.id}
      />
      <SiteSection sites={details.sites} />
    </>
  );
}

export function Scripts({ detail }: { detail: SystemDetail }) {
  return (
    <>
      <Header detail={detail} />
      <ScriptsTab system={detail.system.id} />
    </>
  );
}

export function Lanes({ detail }: { detail: SystemDetail }) {
  const t = useT();
  return (
    <>
      <Header detail={detail} />
      <HyperlaneSection detail={detail} limit={Infinity} />
      <BypassSection system={detail.system.id} />
      <Section id="system.nebula" title={t("system.tabs.nebula")}>
        {detail.nebula ? (
          <Properties>
            <PropertyRow label={t("system.tabs.nebula_name")}>
              {nodeName(detail.nebula.name)}
            </PropertyRow>
            <PropertyRow label={t("system.tabs.nebula_radius")}>{detail.nebula.radius}</PropertyRow>
            <PropertyRow label={t("system.tabs.nebula_systems")}>
              {detail.nebula.systems.length}
            </PropertyRow>
          </Properties>
        ) : (
          <Empty>{t("system.tabs.no_nebula")}</Empty>
        )}
      </Section>
    </>
  );
}

export function Data({ detail }: { detail: SystemDetail }) {
  return (
    <>
      <Header detail={detail} />
      <DataTab addr={{ kind: "system", id: detail.system.id }} path={[]} />
    </>
  );
}

export function Source({ detail }: { detail: SystemDetail }) {
  return (
    <>
      <Header detail={detail} />
      <SourceTab addr={{ kind: "system", id: detail.system.id }} system={detail.system.id} />
    </>
  );
}
