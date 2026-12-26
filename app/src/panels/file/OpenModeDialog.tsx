import { fileName } from "../../lib/paths";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { Dialog, DialogFrame } from "../Dialog";
import { PaintChoice } from "./PaintChoice";
import "./open.css";

/**
 * The question a save asks before it opens: edited as itself or taken into a scenario, with the
 * Paint a Galaxy choice beside the scenario. Without `onSave` the scenario is the only answer.
 */
function OpenAsDialog({
  path,
  onSave,
  onScenario,
  onCancel,
}: {
  path: string;
  onSave?: () => void;
  onScenario: () => void;
  onCancel: () => void;
}) {
  const t = useT();
  const name = fileName(path);
  const heading = onSave
    ? t("file.open_mode.heading", { name })
    : t("file.open_mode.heading_scenario", { name });
  const asScenario = t("file.open_mode.as_scenario_note");
  return (
    <Dialog
      className="dialog"
      label={t(onSave ? "file.open_mode.label" : "file.open_mode.label_scenario")}
      onClose={onCancel}
      onDismiss={onCancel}
    >
      <DialogFrame
        title={heading}
        onSubmit={
          onSave
            ? undefined
            : (e) => {
                e.preventDefault();
                onScenario();
              }
        }
        actions={
          <>
            <button type="button" onClick={onCancel}>
              {t("file.open_mode.cancel")}
            </button>
            {!onSave && (
              <button type="submit" className="primary">
                {t("file.open_mode.continue")}
              </button>
            )}
          </>
        }
      >
        {onSave ? (
          <>
            <button type="button" className="mode-choice" onClick={onSave}>
              <span className="mode-name">{t("file.open_mode.edit_save")}</span>
              <span className="muted">{t("file.open_mode.edit_save_note")}</span>
            </button>
            <div className="mode-group" aria-label={t("file.open_mode.edit_scenario")}>
              <button type="button" className="mode-choice" onClick={onScenario}>
                <span className="mode-name">{t("file.open_mode.edit_scenario")}</span>
                <span className="muted">{asScenario}</span>
              </button>
              <div className="mode-option">
                <PaintChoice />
              </div>
            </div>
          </>
        ) : (
          <>
            <p className="muted">{asScenario}</p>
            <PaintChoice />
          </>
        )}
      </DialogFrame>
    </Dialog>
  );
}

/**
 * Which way a picked save opens: edited as itself, or taken as the start of a scenario. A save
 * already taken as a scenario asks only the Paint a Galaxy choice.
 */
export function OpenModeDialog() {
  const pendingOpen = useFileSessionStore((s) => s.pendingOpen);
  const asScenario = useFileSessionStore((s) => s.pendingAsScenario);
  const chooseOpenMode = useFileSessionStore((s) => s.chooseOpenMode);
  if (pendingOpen === null) return null;
  return (
    <OpenAsDialog
      path={pendingOpen}
      onSave={asScenario ? undefined : () => void chooseOpenMode("save")}
      onScenario={() => void chooseOpenMode("scenario")}
      onCancel={() => void chooseOpenMode(null)}
    />
  );
}
