import type { StarbaseSummary } from "../../../../generated/StarbaseSummary";
import type { Waystation } from "../../../../generated/Waystation";
import { formatPower } from "../../../../lib/details/fleets";
import {
  isWaystationLevel,
  starbaseKeys,
  starbaseName,
  waystationType,
} from "../../../../lib/details/starbaseLabels";
import { capabilityFor } from "../../../../lib/entities";
import { msg } from "../../../../lib/i18n";
import { type Names, entityName } from "../../../../lib/names";
import { useCountryName } from "../../../../store/browserRows";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useOpenEntity } from "../../entity/useEntity";
import { Chip, Icon } from "../../../parts";
import { DrillRow, FocusButton, Section, Swatch } from "../../parts";
import { openOnOverview } from "../openOnOverview";

type Text = ReturnType<typeof useT>;

/** `Research Outpost · Wayline network 2 · 3 stations`; a system the save lists no station in names its type alone. */
function waystationLine(
  kind: string,
  system: number,
  waystations: readonly Waystation[],
  names: Names,
  t: Text,
): string | null {
  const pieces: string[] = [];
  const type = waystationType(kind);
  if (type !== null) pieces.push(names.get(kind) || type);
  const here = waystations.find((w) => w.system === system);
  if (here !== undefined) {
    const stations = waystations.filter((w) => w.network === here.network).length;
    pieces.push(
      t("system.station.wayline_network", { network: String(here.network) }),
      t("counts.waystation", { n: stations }),
    );
  }
  return pieces.length === 0 ? null : pieces.join(" · ");
}

export function StationSection({
  starbase,
  system,
}: {
  starbase: StarbaseSummary;
  system: number;
}) {
  const t = useT();
  const levels = useGameDataStore((s) => s.starbaseLevels);
  const countries = useGalaxyStore((s) => s.countries);
  const waystations = useGalaxyStore((s) => s.waystations);
  const names = useGameDataStore((s) => s.names);
  const ownerName = useCountryName(starbase.owner);
  const opener = useOpenEntity();
  const owner = starbase.owner === null ? undefined : countries.get(starbase.owner);
  const name = entityName("starbase", starbase);
  const level = starbaseName(starbase.level, levels, names);
  const waystation = isWaystationLevel(starbase.level, levels);
  const network = waystation ? waystationLine(starbase.kind, system, waystations, names, t) : null;
  return (
    <Section id="system.station" title={t("system.station.title")}>
      <DrillRow
        requires={capabilityFor("starbase")}
        onOpen={() =>
          openOnOverview(() => opener.open({ kind: "starbase", id: starbase.id }, name))
        }
      >
        <Icon className="stn" keys={starbaseKeys(starbase.level, levels, owner)} glyph="◉" />
        <span>
          <span className="l1">
            <Swatch owner={starbase.owner} />
            {waystation ? level : name}
            {!waystation && <Chip>{level}</Chip>}
            {starbase.shipyard && <Chip>{t("system.station.shipyard")}</Chip>}
          </span>
          <span className="l2">
            {waystation ? (
              network !== null && <span>{network}</span>
            ) : (
              <>
                {ownerName ?? t("system.station.unowned")}
                <span>
                  {t("system.station.contents", {
                    modules: msg("system.station.modules", { n: starbase.modules.length }),
                    buildings: msg("counts.building", { n: starbase.buildings.length }),
                  })}
                </span>
                {starbase.max_hull > 0 && (
                  <span title={t("system.station.hull_title")}>
                    {t("system.station.hull", {
                      hull: formatPower(starbase.hull),
                      max: formatPower(starbase.max_hull),
                    })}
                  </span>
                )}
              </>
            )}
          </span>
        </span>
        <FocusButton name={name} system={system} />
      </DrillRow>
    </Section>
  );
}
