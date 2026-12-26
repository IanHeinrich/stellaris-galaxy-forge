import type { HeldAnomaly, PickerTarget } from "../../../../../lib/details/picker";
import type { StatedAnomalies } from "../../../../../generated/StatedAnomalies";
import type { BodyNoun } from "../../../../../lib/details/nounMessages";
import { bodyNoun, placedAnomaly } from "../../../../../lib/details/spawnFacts";
import { templateName } from "../../../../../lib/names";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { usePlanetDataStore } from "../../../../../store/bodies/planetDataStore";
import { useNamed } from "../../../../useNamed";
import { Icon } from "../../../../parts";
import { PropertyRow, Section } from "../../../parts";
import { PickedRow } from "../../picker/PickedRow";
import { ANOMALY_PICKER } from "./AnomalyPicker";
import { EntityPicker } from "../../picker/EntityPicker";
import type { PlanetSectionProps } from "../planetSection";
import { listed } from "../../../../../lib/text";

/** Who has found `anomaly`: "found by …", "not found yet", or `null` where its source keeps no finders. */
function useFinders(anomaly: HeldAnomaly): string | null {
  const countries = useGalaxyStore((s) => s.countries);
  const t = useT();
  if (anomaly.foundBy === null) return null;
  const finders = anomaly.foundBy.map((id) => {
    const country = countries.get(id);
    return country === undefined
      ? t("core.entity_hash.country", { id: String(id) })
      : templateName(country);
  });
  return finders.length === 0
    ? t("entity.anomaly.not_found")
    : t("entity.anomaly.found_by", { names: listed(finders, "comma") });
}

/** The anomaly waiting on the planet, by the name the game gives its category, and who found it. */
export function AnomalyRow({ anomaly }: { anomaly: HeldAnomaly }) {
  const named = useNamed([anomaly.category]);
  const found = useFinders(anomaly);
  const t = useT();
  return (
    <PropertyRow label={t("entity.anomaly.title")}>
      {named(anomaly.category)}
      {found !== null && (
        <span className="muted">
          {" · "}
          {found}
        </span>
      )}
    </PropertyRow>
  );
}

/**
 * The anomaly as the Anomaly section lists it: its name, who found it, the game's description of
 * its category, and its remove button.
 */
function AnomalyRowView({ anomaly, target }: { anomaly: HeldAnomaly; target: PickerTarget }) {
  const named = useNamed([anomaly.category]);
  const found = useFinders(anomaly);
  const t = useT();
  const name = named(anomaly.category);
  const description = usePlanetDataStore(
    (s) => s.anomalies.get(anomaly.category)?.description ?? null,
  );
  return (
    <PickedRow
      art={<Icon keys={[]} glyph="?" />}
      name={name}
      lines={[
        ...(found === null ? [] : [{ className: "l2" as const, text: found }]),
        ...(description === null
          ? []
          : [{ className: "pl-anomaly-desc" as const, text: description }]),
      ]}
      remove={{
        title: t("entity.anomaly.remove"),
        label: t("entity.common.remove_named", { name }),
        run: () => void target.edits.removeAnomaly(),
      }}
    />
  );
}

/** An anomaly a scenario body's initializer places, by its category's name, with no remove button. */
function PlacedAnomalyRow({ category, noun }: { category: string; noun: BodyNoun }) {
  const named = useNamed([category]);
  const description = usePlanetDataStore((s) => s.anomalies.get(category)?.description ?? null);
  return (
    <PickedRow
      art={<Icon keys={[]} glyph="?" />}
      name={named(category)}
      lines={[
        { className: "l2", text: placedAnomaly(noun) },
        ...(description === null
          ? []
          : [{ className: "pl-anomaly-desc" as const, text: description }]),
      ]}
      remove={null}
    />
  );
}

/** What a scenario body's initializer says of its anomalies: the ones it places. */
function StatedAnomalySection({ anomalies, noun }: { anomalies: StatedAnomalies; noun: BodyNoun }) {
  const t = useT();
  if (anomalies.categories.length === 0) return null;
  return (
    <Section id="planet.anomaly" title={t("entity.anomaly.title")}>
      {anomalies.categories.map((category, i) => (
        <PlacedAnomalyRow key={`${category}-${i}`} category={category} noun={noun} />
      ))}
    </Section>
  );
}

/**
 * The body's anomaly, with its remove button, or the picker that adds one; where the page offers
 * anomalies. A scenario body shows what its initializer says instead.
 */
export function PlanetAnomaly({ read, offers }: PlanetSectionProps) {
  const spawn = read.summary.spawn;
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const t = useT();
  if (spawn !== undefined && !offers.anomaly) {
    return (
      <StatedAnomalySection
        anomalies={spawn.anomalies}
        noun={bodyNoun(read.summary, planetClasses)}
      />
    );
  }
  if (!offers.anomaly) return null;
  const { anomaly } = read.rows;
  return (
    <Section id="planet.anomaly" title={t("entity.anomaly.title")}>
      {anomaly === null ? (
        <EntityPicker kind={ANOMALY_PICKER} target={read.target} />
      ) : (
        <AnomalyRowView anomaly={anomaly} target={read.target} />
      )}
    </Section>
  );
}
