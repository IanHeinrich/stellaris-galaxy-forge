import { shownBodyName } from "../../../../../lib/details/labels";
import { bodyEditHint } from "../../../../../lib/details/planetEdits";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import { InspectorList } from "../../../InspectorList";
import { byText } from "../../../listFilter";
import { Empty, Section } from "../../../parts";
import { AddMoon } from "../../../system/AddButtons";
import { PlanetRow } from "../../../system/sections/Planets";
import type { PlanetSectionProps } from "../planetSection";
import { useGivenNames } from "../../../../useBodyName";

/**
 * The moons around the body, as its system's details list them, each opening its own page, and the
 * button that adds one to a body that can have it.
 */
export function PlanetMoons({ read, offers }: PlanetSectionProps) {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const names = useGameDataStore((s) => s.names);
  const bodies = useCanEdit("bodies");
  const t = useT();
  const { details, summary } = read;
  const given = useGivenNames(details);
  const moons = details.planets.filter((p) => p.parent === summary.id);
  if (moons.length === 0 && !offers.addMoon) return null;
  return (
    <Section id="planet.moons" title={t("entity.moons.title")} count={moons.length}>
      <InspectorList
        id="planet.moons"
        items={moons}
        itemKey={(moon) => moon.id}
        filter={{ pick: byText((moon) => [shownBodyName(moon, given, names)]) }}
        row={(moon) => (
          <PlanetRow
            planet={moon}
            flat
            details={details}
            given={given.get(moon.id)}
            editHint={bodyEditHint(moon.class, bodies, planetClasses, starClasses)}
          />
        )}
        empty={<Empty>{t("entity.moons.none")}</Empty>}
        add={offers.addMoon && <AddMoon system={details.id} body={summary.id} />}
      />
    </Section>
  );
}
