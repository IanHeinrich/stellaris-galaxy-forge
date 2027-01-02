import { useState, type FormEvent } from "react";
import { fileName } from "../../lib/paths";
import { useFileSessionStore, type OpenMode } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { Dialog, DialogFrame } from "../Dialog";
import { RadioChoice } from "../overlays/RadioChoice";
import { PaintChoice } from "./PaintChoice";
import "./open.css";

/**
 * Which way a picked save opens: edited as itself, or taken as the start of a scenario, with the
 * Paint a Galaxy choice under it. A save already taken as a scenario asks only that choice.
 */
export function OpenModeDialog() {
  const path = useFileSessionStore((s) => s.pendingOpen);
  const asScenario = useFileSessionStore((s) => s.pendingAsScenario);
  if (path === null) return null;
  return <OpenAs key={path} path={path} asScenario={asScenario} />;
}

function OpenAs({ path, asScenario }: { path: string; asScenario: boolean }) {
  const t = useT();
  const choose = useFileSessionStore((s) => s.chooseOpenMode);
  const [picked, setPicked] = useState<OpenMode>("save");
  const mode = asScenario ? "scenario" : picked;
  const name = fileName(path);
  const title = t(asScenario ? "file.open_mode.heading_scenario" : "file.open_mode.heading", {
    name,
  });
  const cancel = () => void choose(null);
  const open = (e: FormEvent) => {
    e.preventDefault();
    void choose(mode);
  };
  const way = (key: OpenMode, label: string, note: string) => ({
    key,
    label: (
      <>
        <span className="mode-name">{label}</span>
        <span className="muted">{note}</span>
      </>
    ),
    checked: picked === key,
    onPick: () => setPicked(key),
  });
  return (
    <Dialog
      className="dialog"
      scrim="launch over-window"
      label={title}
      onClose={cancel}
      onDismiss={cancel}
    >
      <DialogFrame
        title={title}
        onSubmit={open}
        actions={
          <>
            <button type="button" onClick={cancel}>
              {t("file.open_mode.cancel")}
            </button>
            <button type="submit" className="primary">
              {t("file.open_mode.open")}
            </button>
          </>
        }
      >
        {asScenario ? (
          <p className="muted">{t("file.open_mode.as_scenario_note")}</p>
        ) : (
          <RadioChoice
            stacked
            label={t("file.open_mode.choices")}
            name="open-mode"
            options={[
              way("save", t("file.open_mode.edit_save"), t("file.open_mode.edit_save_note")),
              way(
                "scenario",
                t("file.open_mode.edit_scenario"),
                t("file.open_mode.as_scenario_note"),
              ),
            ]}
          />
        )}
        {mode === "scenario" && <PaintChoice />}
      </DialogFrame>
    </Dialog>
  );
}
