import { useState, type FormEvent } from "react";
import { msg } from "../../lib/i18n";
import { useEditorStore, type EditorState } from "../../store/editorStore";
import { useT } from "../../store/languageStore";
import { Dialog, DialogFrame } from "../Dialog";
import { EditButton } from "../EditControls";
import "./overlays.css";

/**
 * How many automatic fallen empire zones to fit. The mod would fill the empty space on its own
 * at game start; fitting them here puts them on the map where they can be seen and moved.
 */
export function FeZoneFitDialog() {
  const prompt = useEditorStore((s) => s.feZoneFitPrompt);
  return prompt === null ? null : <FeZoneFitForm prompt={prompt} />;
}

/** The dialog's form for `prompt`, mounted afresh each time it opens. */
function FeZoneFitForm({ prompt }: { prompt: NonNullable<EditorState["feZoneFitPrompt"]> }) {
  const t = useT();
  const cancel = useEditorStore((s) => s.cancelFeZoneFit);
  const fit = useEditorStore((s) => s.fitFeZones);
  const { candidates, automatic } = prompt;
  const [count, setCount] = useState(automatic > 0 ? Math.min(automatic, candidates) : candidates);
  const roomless = candidates === 0;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (roomless) return;
    void fit(count);
  };

  return (
    <Dialog
      className="dialog"
      label={t("overlays.fe_zone_fit.title")}
      onClose={cancel}
      onDismiss={cancel}
    >
      <DialogFrame
        title={t("overlays.fe_zone_fit.title")}
        onSubmit={submit}
        actions={
          <>
            <button type="button" onClick={cancel}>
              {t("overlays.fe_zone_fit.cancel")}
            </button>
            <EditButton type="submit" sends="SetFeZone" className="primary" disabled={roomless}>
              {roomless
                ? t("overlays.fe_zone_fit.no_room")
                : t("overlays.fe_zone_fit.fit", { zones: msg("counts.zone", { n: count }) })}
            </EditButton>
          </>
        }
      >
        <div className="muted">{t("overlays.fe_zone_fit.note")}</div>
        <div className="field">
          <span>{t("overlays.fe_zone_fit.zones")}</span>
          <div className="fe-zone-fit-slider">
            <span className="muted">{t("overlays.fe_zone_fit.none")}</span>
            <input
              type="range"
              min={0}
              max={candidates}
              step={1}
              value={count}
              disabled={roomless}
              autoFocus
              onChange={(e) => setCount(Number(e.currentTarget.value))}
              aria-label={t("overlays.fe_zone_fit.slider")}
            />
            <span className="muted">{t("overlays.fe_zone_fit.all")}</span>
          </div>
          <output className="fe-zone-fit-count">
            {t("overlays.fe_zone_fit.count", { count: String(count), total: String(candidates) })}
          </output>
        </div>
      </DialogFrame>
    </Dialog>
  );
}
