import type { CSSProperties } from "react";
import type { UpdateProgress } from "../../generated/UpdateProgress";
import type { UpdateView } from "../../generated/UpdateView";
import { t } from "../../lib/i18n";
import { notesSince, type NoteSpan } from "../../lib/releaseNotes";
import { useT } from "../../store/app/languageStore";
import { updateBusy, useUpdateStore, type UpdateStatus } from "../../store/app/updateStore";
import { formatSize, formatWhen } from "../../lib/text";
import { Dialog, DialogFrame } from "../Dialog";
import { ProgressBar } from "../dialogs/ProgressBar";
import "./overlays.css";

export interface UpdateBodyProps {
  status: UpdateStatus;
  version: string | null;
  update: UpdateView | null;
  progress: UpdateProgress | null;
  error: string | null;
  onInstall(): void;
  onReleases(): void;
  onRate(): void;
  onSkip(): void;
  onClose(): void;
}

/** The manifest's date as the open screen writes one; the raw string when it will not parse. */
function published(date: string): string {
  const at = Date.parse(date);
  return Number.isNaN(at) ? date : formatWhen(at / 1000);
}

/** How far the download has got, in the sizes the open screen uses for files. */
function downloadLabel(progress: UpdateProgress | null): string {
  if (progress === null) return t("overlays.update.download_starting");
  if (progress.done) return t("overlays.update.download_done");
  const got = formatSize(progress.downloaded);
  if (progress.total === null) return t("overlays.update.download_got", { got });
  return t("overlays.update.download_of", { got, total: formatSize(progress.total) });
}

function Spans({ spans }: { spans: NoteSpan[] }) {
  return spans.map((span, i) =>
    span.kind === "code" ? (
      <code key={i}>{span.text}</code>
    ) : span.kind === "strong" ? (
      <strong key={i}>{span.text}</strong>
    ) : (
      span.text
    ),
  );
}

/** The notes of each version since `running`, with Added, Changed and Fixed under its number. */
function ReleaseNotes({ notes, running }: { notes: string; running: string | null }) {
  const blocks = notesSince(notes, running);
  const Heading = blocks.some((b) => b.kind === "version") ? "h3" : "h2";
  return (
    <div className="update-notes">
      {blocks.map((block, i) =>
        block.kind === "version" ? (
          <h2 key={i} className="update-version">
            {t("overlays.update.version", { version: block.version })}
          </h2>
        ) : block.kind === "heading" ? (
          <Heading key={i}>
            <Spans spans={block.spans} />
          </Heading>
        ) : block.kind === "list" ? (
          <ul key={i}>
            {block.items.map((item, j) => (
              <li key={j}>
                <Spans spans={item.spans} />
                {item.items.length > 0 && (
                  <ul>
                    {item.items.map((nested, k) => (
                      <li key={k}>
                        <Spans spans={nested} />
                      </li>
                    ))}
                  </ul>
                )}
              </li>
            ))}
          </ul>
        ) : (
          <p key={i}>
            <Spans spans={block.spans} />
          </p>
        ),
      )}
    </div>
  );
}

function DownloadState({
  progress,
  downloaded,
}: {
  progress: UpdateProgress | null;
  downloaded: boolean;
}) {
  const total = downloaded ? null : (progress?.total ?? null);
  const fraction = total === null || total === 0 ? null : (progress?.downloaded ?? 0) / total;
  return (
    <div className="update-download">
      <ProgressBar label={t("overlays.update.downloading")} fraction={fraction} />
      <div className="muted">
        {downloaded ? t("overlays.update.download_done") : downloadLabel(progress)}
      </div>
      <div className="muted">{t("overlays.update.installer_note")}</div>
    </div>
  );
}

/** What the dialog says, with nothing of its own to remember, so a test can render it with props. */
export function UpdateBody({
  status,
  version,
  update,
  progress,
  error,
  onInstall,
  onReleases,
  onRate,
  onSkip,
  onClose,
}: UpdateBodyProps) {
  const t = useT();
  const releases = (
    <button type="button" onClick={onReleases}>
      {t("overlays.update.releases")}
    </button>
  );
  if (status === "failed") {
    return (
      <DialogFrame
        title={t("overlays.update.failed")}
        bodyClassName="question-body"
        actions={
          <>
            <button type="button" onClick={onClose}>
              {t("overlays.update.close")}
            </button>
            {releases}
          </>
        }
      >
        <p className="warn">{error ?? t("overlays.update.check_failed")}</p>
      </DialogFrame>
    );
  }

  if (update === null) {
    const current = status === "current";
    const title = t(current ? "overlays.update.current" : "overlays.update.checking");
    return (
      <DialogFrame
        title={title}
        bodyClassName="question-body"
        actions={
          <button type="button" onClick={onClose}>
            {t("overlays.update.close")}
          </button>
        }
      >
        {current ? (
          <p>{t("overlays.update.up_to_date", { version: version ?? "" })}</p>
        ) : (
          <ProgressBar label={title} fraction={null} />
        )}
      </DialogFrame>
    );
  }

  const busy = updateBusy(status);
  const installing = status === "installing";
  const installs = update.install === "app";
  return (
    <DialogFrame
      title={t("overlays.update.available", { version: update.version })}
      bodyClassName="question-body"
      actions={
        <>
          <button type="button" disabled={installing} onClick={onClose}>
            {t("overlays.update.later")}
          </button>
          <button type="button" disabled={busy} onClick={onSkip}>
            {t("overlays.update.skip")}
          </button>
          {installs ? (
            <>
              {releases}
              <button type="button" className="primary" disabled={busy} onClick={onInstall}>
                {t("overlays.update.install")}
              </button>
            </>
          ) : (
            <button type="button" className="primary" onClick={onReleases}>
              {t("overlays.update.releases")}
            </button>
          )}
        </>
      }
    >
      <p className="muted">
        {update.date === null
          ? t("overlays.update.running", {
              version: version ?? t("overlays.update.unknown_version"),
            })
          : t("overlays.update.running_published", {
              version: version ?? t("overlays.update.unknown_version"),
              date: published(update.date),
            })}
      </p>
      {busy && <DownloadState progress={progress} downloaded={installing} />}
      {error !== null && <p className="warn">{error}</p>}
      {update.install === "manual" && <p>{t("overlays.update.manual")}</p>}
      {update.notes !== "" && <ReleaseNotes notes={update.notes} running={version} />}
      {update.notes !== "" && (
        <p className="update-rate">
          {t("overlays.update.rate_ask")}{" "}
          <button type="button" className="link" onClick={onRate}>
            {t("overlays.update.rate_link")}
          </button>
        </p>
      )}
    </DialogFrame>
  );
}

const COVERS_WINDOW: CSSProperties = { position: "fixed", zIndex: 10 };

/** What a check found, and what can be done about it. */
export function UpdateDialog() {
  const t = useT();
  const status = useUpdateStore((s) => s.status);
  const version = useUpdateStore((s) => s.version);
  const update = useUpdateStore((s) => s.update);
  const progress = useUpdateStore((s) => s.progress);
  const error = useUpdateStore((s) => s.error);
  const install = useUpdateStore((s) => s.install);
  const openReleases = useUpdateStore((s) => s.openReleases);
  const openWorkshop = useUpdateStore((s) => s.openWorkshop);
  const skip = useUpdateStore((s) => s.skip);
  const dismissDialog = useUpdateStore((s) => s.dismissDialog);
  const shown = useUpdateStore((s) => s.dialog);
  if (!shown) return null;

  const installing = status === "installing";
  const dialog = (
    <Dialog
      className={update === null ? "dialog question-dialog" : "dialog update-dialog"}
      scrim="launch over-window"
      label={t("overlays.update.label")}
      onClose={dismissDialog}
      onDismiss={installing ? undefined : dismissDialog}
    >
      <UpdateBody
        status={status}
        version={version}
        update={update}
        progress={progress}
        error={error}
        onInstall={() => void install()}
        onReleases={() => void openReleases()}
        onRate={() => void openWorkshop()}
        onSkip={skip}
        onClose={dismissDialog}
      />
    </Dialog>
  );
  if (!installing) return dialog;
  // Without a scrim that dismisses it, the dialog needs one of its own. The new parent also mounts
  // it afresh, so it takes the focus from any field outside it.
  return (
    <div className="launch" style={COVERS_WINDOW}>
      {dialog}
    </div>
  );
}
