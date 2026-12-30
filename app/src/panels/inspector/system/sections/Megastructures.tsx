import type { MegastructureSummary } from "../../../../generated/MegastructureSummary";
import { MEGASTRUCTURE_ICON_KEY } from "../../../../lib/details/icons";
import {
  isGatewayMegastructure,
  megastructureParts,
} from "../../../../lib/megastructures/megastructureLabels";
import {
  megastructurePageNeeds,
  NO_MEGASTRUCTURES,
  originMark,
  originOf,
} from "../../../../lib/megastructures/placedRows";
import { documentCapabilities, supports } from "../../../../lib/capabilities";
import { entityName } from "../../../../lib/names";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useCountryName } from "../../../../store/browserRows";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useOpenEntity } from "../../entity/useEntity";
import { Chip, Icon, OriginMark } from "../../../parts";
import { InspectorList } from "../../InspectorList";
import { byText } from "../../listFilter";
import { DrillRow, Empty, FocusButton, Section, Swatch } from "../../parts";
import { gatewayActive } from "../../rows";
import { AddToSystem } from "../AddButtons";
import { openOnOverview } from "../openOnOverview";

function MegastructureRowView({
  megastructure,
  system,
}: {
  megastructure: MegastructureSummary;
  system: number;
}) {
  const t = useT();
  const owner = useCountryName(megastructure.owner);
  const bypasses = useGalaxyStore((s) => s.bypasses);
  const names = useGameDataStore((s) => s.names);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const opener = useOpenEntity();
  const orbits = useDetailsStore((s) =>
    megastructure.planet === null
      ? undefined
      : s.details.get(system)?.planets.find((p) => p.id === megastructure.planet),
  );
  const origin = originOf(megastructure);
  const needs = megastructurePageNeeds(origin);
  const opens = useFileSessionStore(
    (s) => needs !== null && supports(documentCapabilities(s), needs),
  );
  const parsed = megastructureParts(megastructure.kind, types);
  const name = names.get(megastructure.kind) ?? parsed.name;
  const gateway = isGatewayMegastructure(megastructure.kind, types);
  const state = gateway
    ? gatewayActive(bypasses, system)
      ? t("system.megastructures.active")
      : t("system.megastructures.inactive")
    : parsed.state;
  const mark = originMark(origin, opens);
  return (
    <DrillRow
      requires={needs ?? undefined}
      inert={needs === null}
      onOpen={() =>
        openOnOverview(() => opener.open({ kind: "megastructure", id: megastructure.id }, name))
      }
    >
      <Icon className="pi mega" keys={[MEGASTRUCTURE_ICON_KEY]} glyph="◈" />
      <span>
        <span className="l1">
          <Swatch owner={megastructure.owner} />
          {name}
          {state && <Chip warn={parsed.warn && !gateway}>{state}</Chip>}
          {mark !== null && <OriginMark mark={mark} />}
        </span>
        <span className="l2">
          {owner ?? t("system.megastructures.unowned")}
          {megastructure.planet !== null && (
            <span>
              {t("system.megastructures.around", {
                name:
                  orbits === undefined ? `#${megastructure.planet}` : entityName("planet", orbits),
              })}
            </span>
          )}
        </span>
      </span>
      <FocusButton name={name} system={system} />
    </DrillRow>
  );
}

/** The system's megastructures; with the button that adds one where the document can. */
export function MegastructureSection({
  megastructures,
  system,
}: {
  megastructures: MegastructureSummary[];
  system: number;
}) {
  const t = useT();
  const names = useGameDataStore((s) => s.names);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const addable = useFileSessionStore((s) => documentCapabilities(s).add_megastructures !== "none");
  if (megastructures.length === 0 && !addable) return null;
  return (
    <Section
      id="system.megastructures"
      title={t("system.megastructures.title")}
      count={megastructures.length}
    >
      <InspectorList
        id="system.megastructures"
        items={megastructures}
        itemKey={(megastructure) => megastructure.id}
        filter={{
          pick: byText(({ kind }) => [names.get(kind) ?? megastructureParts(kind, types).name]),
        }}
        row={(megastructure) => (
          <MegastructureRowView megastructure={megastructure} system={system} />
        )}
        empty={<Empty>{t(NO_MEGASTRUCTURES)}</Empty>}
        add={<AddToSystem add="megastructure" system={system} />}
      />
    </Section>
  );
}
