import type { Progress } from "../../generated/Progress";
import { t, type MessageKey } from "../../lib/i18n";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { documentLoading } from "../../store/file/fileSessionStore.saveGate";
import { useT } from "../../store/app/languageStore";
import { Dialog } from "../Dialog";
import { ProgressBar } from "../dialogs/ProgressBar";
import "./loading.css";

const PHASE: Record<string, MessageKey> = {
  read: "overlays.loading.read",
  project: "overlays.loading.project",
  validate: "overlays.loading.validate",
  write: "overlays.loading.write",
  done: "overlays.loading.done",
};

function phaseLabel(progress: Progress): string {
  const known = PHASE[progress.phase];
  return t("overlays.loading.phase", {
    phase: known === undefined ? progress.phase : t(known),
    percent: String(Math.round(progress.fraction * 100)),
  });
}

/**
 * The one indicator for a document being opened or reloaded, whichever entry point started it.
 * It carries no controls: an open cannot be cancelled.
 */
export function LoadingOverlay() {
  const t = useT();
  const loading = useFileSessionStore(documentLoading);
  const settling = useFileSessionStore((s) => s.settling);
  const name = useFileSessionStore((s) => s.loadingName);
  const progress = useFileSessionStore((s) => s.progress);
  if (!loading && !settling) return null;

  const title =
    name === null ? t("overlays.loading.opening") : t("overlays.loading.opening_named", { name });
  return (
    <div className="launch loading-scrim">
      <Dialog className="start-card loading-card" label={title} onClose={() => undefined}>
        <h1>{title}</h1>
        <div className="progress-label" aria-live="polite">
          {settling
            ? t("overlays.loading.scripts")
            : progress === null
              ? t("overlays.loading.working")
              : phaseLabel(progress)}
        </div>
        <ProgressBar
          label={t("overlays.loading.opening")}
          fraction={settling ? null : (progress?.fraction ?? null)}
        />
      </Dialog>
    </div>
  );
}
