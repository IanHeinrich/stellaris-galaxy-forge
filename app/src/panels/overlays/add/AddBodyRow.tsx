import { memo } from "react";
import type { BodyClassPick } from "../../../generated/BodyClassPick";
import { RANDOM_BODY_LABEL } from "../../../lib/addBody";
import { classLine } from "../../../lib/addBodyRows";
import { planetTint } from "../../../lib/details/icons";
import { toCss } from "../../../lib/visual/color";
import { useT } from "../../../store/app/languageStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { Icon } from "../../parts";
import { modelThumb } from "../builders/look";

/** One class, or a random one for null: a small picture beside its name and what it is. */
export const AddBodyRow = memo(function AddBodyRow({ pick }: { pick: BodyClassPick | null }) {
  const t = useT();
  const classes = useGameDataStore((s) => s.planetClasses);
  if (pick === null) {
    return (
      <>
        <span className="ab-icon ab-random" aria-hidden="true">
          ?
        </span>
        <span className="ab-name">
          {t(RANDOM_BODY_LABEL)}
          <span className="muted ab-line">{t("edits.add_body.as_the_game_picks")}</span>
        </span>
      </>
    );
  }
  const { key, name } = pick;
  return (
    <>
      <Icon
        className="ab-icon"
        keys={modelThumb({ id: 0, class: key }, classes.get(key), null)}
        style={{ background: toCss(planetTint(key)) }}
        lazy
      />
      <span className="ab-name">
        {name}
        <span className="muted ab-line">{classLine(pick, classes)}</span>
      </span>
    </>
  );
});
