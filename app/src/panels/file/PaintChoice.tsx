import { PAINT_CHECK, PAINT_CHOICE_WHY, PAINT_UNTICKED } from "../../lib/scenario/paintCopy";
import { useT } from "../../store/app/languageStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { PaintModStatus } from "../chrome/PaintModStatus";
import { HelpLink } from "../HelpLink";

/**
 * The Paint a Galaxy checkbox of every dialog that asks the Paint question: the user's standing
 * choice, the mod's status while it is ticked, and a warning while it is not.
 */
export function PaintChoice() {
  const t = useT();
  const paint = usePaintModStore((s) => s.paintChoice);
  const setPaintChoice = usePaintModStore((s) => s.setPaintChoice);
  return (
    <div className="paint-choice">
      <span className="paint-choice-box">
        <label className="edit-field edit-toggle">
          <input
            type="checkbox"
            checked={paint}
            onChange={(e) => setPaintChoice(e.currentTarget.checked)}
          />
          {t(PAINT_CHECK)}
        </label>
        <HelpLink place="paintChoice" topic={t("file.paint_choice.help_topic")} />
      </span>
      <span className="setup-why">{t(PAINT_CHOICE_WHY)}</span>
      {paint ? (
        <PaintModStatus />
      ) : (
        <span className="setup-warn" role="alert">
          <span aria-hidden="true">⚠</span>
          {t(PAINT_UNTICKED)}
        </span>
      )}
    </div>
  );
}
