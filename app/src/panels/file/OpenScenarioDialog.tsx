import { useState, type FormEvent } from "react";
import {
  NEVER_WARN,
  NEVER_WARN_WHY,
  OPEN_FOR_PAINT_MOD_OFF,
  OPEN_NOT_FOR_PAINT,
  OPEN_PAINT_MOD_OFF,
} from "../../lib/scenario/paintCopy";
import { fileName } from "../../lib/paths";
import { useFileSessionStore, type ScenarioPrompt } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { standingProfile, usePaintModStore } from "../../store/file/paintModStore";
import { PaintModStatus } from "../chrome/PaintModStatus";
import { Dialog, DialogFrame } from "../Dialog";
import { PaintChoice } from "./PaintChoice";
import "./open.css";

/**
 * The Paint a Galaxy question a scenario file asks before it opens: whether to edit one that
 * isn't for the mod as if it were, or a warning that the mod one is for is off.
 */
export function OpenScenarioDialog() {
  const prompt = useFileSessionStore((s) => s.scenarioPrompt);
  if (prompt === null) return null;
  return <Question key={prompt.path} prompt={prompt} />;
}

function Question({ prompt }: { prompt: ScenarioPrompt }) {
  const t = useT();
  const answer = useFileSessionStore((s) => s.answerScenarioPrompt);
  const setWarnNotForPaint = usePaintModStore((s) => s.setWarnNotForPaint);
  const [neverWarn, setNeverWarn] = useState(false);
  const notForPaint = prompt.kind === "not_for_paint";

  const cancel = () => answer(null);
  const proceed = (e: FormEvent) => {
    e.preventDefault();
    if (notForPaint && neverWarn) setWarnNotForPaint(false);
    answer(notForPaint ? standingProfile() : "plain");
  };
  return (
    <Dialog
      className="dialog"
      label={t("file.open_scenario.label")}
      onClose={cancel}
      onDismiss={cancel}
    >
      <DialogFrame
        title={t("file.open_scenario.title", { name: fileName(prompt.path) })}
        onSubmit={proceed}
        note={notForPaint && <p className="hint never-warn-why">{t(NEVER_WARN_WHY)}</p>}
        actions={
          <>
            {notForPaint && (
              <label className="hint never-warn">
                <input
                  type="checkbox"
                  checked={neverWarn}
                  onChange={(e) => setNeverWarn(e.currentTarget.checked)}
                />
                {t(NEVER_WARN)}
              </label>
            )}
            <button type="button" onClick={cancel}>
              {t("file.open_scenario.cancel")}
            </button>
            <button type="submit" className="primary">
              {t("file.open_scenario.continue")}
            </button>
          </>
        }
      >
        {notForPaint ? (
          <>
            <p className="muted">{t(OPEN_NOT_FOR_PAINT)}</p>
            <PaintChoice />
          </>
        ) : (
          <>
            <p className="setup-warn" role="alert">
              <span aria-hidden="true">⚠</span>
              {t(prompt.forPaint ? OPEN_FOR_PAINT_MOD_OFF : OPEN_PAINT_MOD_OFF)}
            </p>
            <PaintModStatus />
          </>
        )}
      </DialogFrame>
    </Dialog>
  );
}
