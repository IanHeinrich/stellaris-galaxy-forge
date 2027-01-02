import type { PlanetSummary } from "../../../../generated/PlanetSummary";
import { HOME_PLANET_TITLE, START_PLANET_TITLE } from "../../../../lib/details/spawnFacts";
import { useT } from "../../../../store/app/languageStore";
import { Chip } from "../../../parts";
import { Hinted } from "../../states";

/** The chips that say who lives on a body, on its page's head and its list row. */
export function BodyChips({
  body,
}: {
  body: Pick<PlanetSummary, "capital" | "pre_ftl" | "spawn">;
}) {
  const t = useT();
  return (
    <>
      {body.capital && <Chip>{t("entity.body_chips.capital")}</Chip>}
      {body.pre_ftl && <Chip>{t("entity.body_chips.pre_ftl")}</Chip>}
      {body.spawn?.starting_planet && (
        <Hinted
          label={t("entity.body_chips.start_planet_label")}
          hint={t(START_PLANET_TITLE)}
          focusable={false}
        >
          <Chip>{t("entity.body_chips.start_planet")}</Chip>
        </Hinted>
      )}
      {body.spawn?.home_planet && (
        <Hinted
          label={t("entity.body_chips.home_planet_label")}
          hint={t(HOME_PLANET_TITLE)}
          focusable={false}
        >
          <Chip>{t("entity.body_chips.home_planet")}</Chip>
        </Hinted>
      )}
    </>
  );
}
