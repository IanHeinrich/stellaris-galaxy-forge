import type { RolledStar } from "../../../../../lib/details/classList";
import { starListSource } from "../../../../../lib/details/spawnFacts";
import { useT } from "../../../../../store/app/languageStore";
import { OddsList } from "../../../entity/picker/OddsBar";
import { Section } from "../../../parts";
import { Hinted, Rolled } from "../../../states";
import { useStarOdds } from "./useStarOdds";

/** The star classes an `rl_` list draws a star from, likeliest first, each with its bar and odds. */
export function StarOddsList({ star }: { star: RolledStar }) {
  return <OddsList rows={useStarOdds(star)} />;
}

/** The star classes an `rl_` list draws the system's star from, likeliest first, with the odds the game's files give. */
export function StarListSection({ star }: { star: RolledStar }) {
  const t = useT();
  return (
    <Section
      id="system.starList"
      title={t("system.star_list.title")}
      count={star.members.length}
      summary={
        <Hinted
          label={t("system.star_list.title")}
          hint={starListSource(star.list)}
          focusable={false}
        >
          <Rolled>{t("system.star_list.rolled")}</Rolled>
        </Hinted>
      }
    >
      <StarOddsList star={star} />
    </Section>
  );
}
