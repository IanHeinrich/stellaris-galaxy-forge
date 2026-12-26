import { useState } from "react";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import {
  NEVER_WARN,
  NEVER_WARN_WHY,
  OPEN_FOR_PAINT_MOD_OFF,
  OPEN_PAINT_MOD_OFF,
} from "../../lib/scenario/paintCopy";
import { fileName } from "../../lib/paths";
import { useFileSessionStore, type ScenarioPrompt } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { PaintModStatus } from "../chrome/PaintModStatus";
import { QuestionDialog } from "../dialogs/QuestionDialog";
import "./open.css";

/**
 * The Paint a Galaxy question a scenario file asks before it opens: whether to edit one that
 * isn't for the mod as if it were, or a warning that the mod one is for is off.
 */
export function OpenScenarioDialog() {
  const prompt = useFileSessionStore((s) => s.scenarioPrompt);
  if (prompt === null) return null;
  return prompt.kind === "not_for_paint" ? (
    <ForTheMod key={prompt.path} prompt={prompt} />
  ) : (
    <ModOff prompt={prompt} />
  );
}

function ForTheMod({ prompt }: { prompt: ScenarioPrompt }) {
  const t = useT();
  const answer = useFileSessionStore((s) => s.answerScenarioPrompt);
  const setWarnNotForPaint = usePaintModStore((s) => s.setWarnNotForPaint);
  const [neverWarn, setNeverWarn] = useState(false);
  const open = (profile: ScenarioProfile) => () => {
    if (neverWarn) setWarnNotForPaint(false);
    answer(profile);
  };
  return (
    <QuestionDialog
      title={t("file.open_scenario.ask_for_mod", { name: fileName(prompt.path) })}
      onCancel={() => answer(null)}
      answers={[
        { label: t("file.open_scenario.as_it_is"), onPick: open("plain") },
        { label: t("file.open_scenario.for_mod"), onPick: open("paint_a_galaxy") },
      ]}
    >
      <p>{t("file.open_scenario.not_for_mod")}</p>
      <PaintModStatus />
      <label className="never-warn">
        <input
          type="checkbox"
          checked={neverWarn}
          onChange={(e) => setNeverWarn(e.currentTarget.checked)}
        />
        {t(NEVER_WARN)}
      </label>
      {neverWarn && <p className="hint never-warn-why">{t(NEVER_WARN_WHY)}</p>}
    </QuestionDialog>
  );
}

function ModOff({ prompt }: { prompt: ScenarioPrompt }) {
  const t = useT();
  const answer = useFileSessionStore((s) => s.answerScenarioPrompt);
  return (
    <QuestionDialog
      title={t("file.open_scenario.ask_mod_off", { name: fileName(prompt.path) })}
      onCancel={() => answer(null)}
      answers={[{ label: t("file.open_scenario.open"), onPick: () => answer("plain") }]}
    >
      <p>{t(prompt.forPaint ? OPEN_FOR_PAINT_MOD_OFF : OPEN_PAINT_MOD_OFF)}</p>
      <PaintModStatus />
    </QuestionDialog>
  );
}
