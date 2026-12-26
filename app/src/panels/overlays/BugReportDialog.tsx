import { useRef, type ReactNode } from "react";
import type { BugReportFile } from "../../generated/BugReportFile";
import type { BugReportFileKind } from "../../generated/BugReportFileKind";
import type { BugReportPhase } from "../../generated/BugReportPhase";
import { failureText, FILE_LABELS, MISSING_LINES, PLACE_LABELS } from "../../lib/bugReportCopy";
import { t } from "../../lib/i18n";
import { formatSize } from "../../lib/text";
import {
  canSend,
  missingAnswer,
  offeredFiles,
  useBugReportStore,
  type BugReportStage,
} from "../../store/app/bugReportStore";
import { useT } from "../../store/app/languageStore";
import { Dialog, DialogFrame } from "../Dialog";
import { dropRepeat } from "../keys";
import "./loading.css";
import "./overlays.css";
import { RadioChoice } from "./RadioChoice";

/** The most characters of each answer, which the report server holds to as well. */
const MAX_ANSWER = 5000;
const MAX_CONTACT = 200;

/** The bug report form, the report on its way, and the number it got. */
export function BugReportDialog() {
  const t = useT();
  const open = useBugReportStore((s) => s.open);
  const stage = useBugReportStore((s) => s.stage);
  const close = useBugReportStore((s) => s.closeReport);
  if (!open) return null;
  // Only Cancel ends a report on its way, so a stray key can't.
  const dismiss = stage.at === "sending" ? () => undefined : close;

  return (
    <Dialog
      className="dialog report-dialog"
      scrim="launch over-window"
      label={t("chrome.report.open")}
      onClose={dismiss}
      onDismiss={dismiss}
    >
      <Stage stage={stage} />
    </Dialog>
  );
}

function Stage({ stage }: { stage: BugReportStage }) {
  switch (stage.at) {
    case "form":
      return <ReportForm stopped={stage.stopped} />;
    case "sending":
      return <Sending phase={stage.phase} cancelling={stage.cancelling} />;
    case "sent":
      return <Sent number={stage.number} missing={stage.missing} />;
  }
}

function ReportForm({ stopped }: Pick<Extract<BugReportStage, { at: "form" }>, "stopped">) {
  const t = useT();
  const form = useBugReportStore((s) => s.form);
  const report = useBugReportStore((s) => s.report);
  const error = useBugReportStore((s) => s.error);
  const ready = useBugReportStore(canSend);
  const fill = useBugReportStore((s) => s.fill);
  const send = useBugReportStore((s) => s.send);
  const close = useBugReportStore((s) => s.closeReport);
  const incomplete = useBugReportStore((s) => s.incomplete);
  const openFileUnread = useBugReportStore((s) => s.openFileUnread);
  const missing = missingAnswer({ form });
  const what = useRef<HTMLTextAreaElement>(null);
  const place = useRef<HTMLDivElement>(null);

  const press = () => {
    if (missing === "what") what.current?.focus();
    if (missing === "place") place.current?.querySelector("input")?.focus();
    void send();
  };
  return (
    <DialogFrame
      title={t("chrome.report.open")}
      bodyClassName="report-form"
      actions={
        <>
          <span className="hint muted">{t("chrome.report.nothing_sent")}</span>
          <button type="button" autoFocus={stopped !== null} onClick={close}>
            {t("chrome.report.close")}
          </button>
          <button type="button" className="primary" disabled={!ready} onClick={press}>
            {t("chrome.report.send")}
          </button>
        </>
      }
      note={<PostYourself />}
    >
      {stopped !== null && (
        <div className="error-box" role="alert">
          {stopped === "cancelled" ? t("chrome.report.failure.cancelled") : failureText(stopped)}{" "}
          {t("chrome.report.kept")}
        </div>
      )}
      <Field label={t("chrome.report.what")}>
        <textarea
          ref={what}
          autoFocus={stopped === null}
          aria-required
          rows={4}
          maxLength={MAX_ANSWER}
          value={form.what}
          onChange={(e) => fill({ what: e.target.value })}
        />
        {incomplete && form.what.trim() === "" && (
          <span className="warn">{t("chrome.report.need_what")}</span>
        )}
      </Field>
      <Field label={t("chrome.report.before")} optional>
        <textarea
          rows={3}
          maxLength={MAX_ANSWER}
          value={form.before}
          onChange={(e) => fill({ before: e.target.value })}
        />
      </Field>
      <div ref={place}>
        <RadioChoice
          label={t("chrome.report.place")}
          name="bug-place"
          options={(["app", "game"] as const).map((place) => ({
            key: place,
            label: t(PLACE_LABELS[place]),
            checked: form.place === place,
            onPick: () => fill({ place }),
          }))}
          after={
            incomplete &&
            form.place === null && <span className="warn">{t("chrome.report.need_place")}</span>
          }
        />
      </div>
      <Field label={t("chrome.report.contact")} optional>
        <input
          type="text"
          maxLength={MAX_CONTACT}
          placeholder={t("chrome.report.contact_example")}
          value={form.contact}
          onChange={(e) => fill({ contact: e.target.value })}
        />
        <span className="muted">{t("chrome.report.contact_use")}</span>
      </Field>
      <FileList />
      {openFileUnread && <p className="warn">{t("chrome.report.open_file_unread")}</p>}
      <details>
        <summary>{t("chrome.report.text")}</summary>
        <textarea
          readOnly
          className="report-text"
          aria-label={t("chrome.report.text")}
          placeholder={error === null ? t("chrome.report.reading") : undefined}
          value={report ?? ""}
        />
      </details>
      {error !== null && <p className="warn">{error}</p>}
    </DialogFrame>
  );
}

function Field({
  label,
  optional = false,
  children,
}: {
  label: string;
  optional?: boolean;
  children: ReactNode;
}) {
  const t = useT();
  return (
    <label className="report-field">
      <span>
        {label}
        {optional && <span className="muted"> {t("chrome.report.optional")}</span>}
      </span>
      {children}
    </label>
  );
}

/** The files there are to send, each with a tick to leave it out. */
function FileList() {
  const t = useT();
  const form = useBugReportStore((s) => s.form);
  const files = useBugReportStore((s) => s.files);
  const setFile = useBugReportStore((s) => s.setFile);
  const offered = offeredFiles({ files, form });
  if (offered.length === 0) return null;
  return (
    <div role="group" aria-label={t("chrome.report.files")}>
      <span>{t("chrome.report.files")}</span>
      {offered.map(({ kind, name, size }) => (
        <label key={kind} className="editor-chooser-row">
          <input
            type="checkbox"
            checked={!form.left.includes(kind)}
            onChange={(e) => setFile(kind, e.target.checked)}
          />
          <span>
            {t(FILE_LABELS[kind])}{" "}
            <span className="muted">
              {name} · {formatSize(size)}
            </span>
          </span>
        </label>
      ))}
    </div>
  );
}

/** The ways to post the report without sending it from here. */
function PostYourself() {
  const t = useT();
  const report = useBugReportStore((s) => s.report);
  const copied = useBugReportStore((s) => s.copied);
  const copy = useBugReportStore((s) => s.copy);
  const openLogFolder = useBugReportStore((s) => s.openLogFolder);
  const openBugReports = useBugReportStore((s) => s.openBugReports);
  const openNewIssue = useBugReportStore((s) => s.openNewIssue);
  return (
    <div className="report-yourself" onKeyDown={dropRepeat}>
      <span className="muted">{t("chrome.report.yourself")}</span>
      <button type="button" className="link" disabled={report === null} onClick={() => void copy()}>
        {t(copied ? "chrome.report.copied" : "chrome.report.copy")}
      </button>
      <button type="button" className="link" onClick={() => void openBugReports()}>
        {t("chrome.report.steam")}
      </button>
      <button type="button" className="link" onClick={() => void openNewIssue()}>
        {t("chrome.report.github")}
      </button>
      <button type="button" className="link" onClick={() => void openLogFolder()}>
        {t("chrome.report.log_folder")}
      </button>
    </div>
  );
}

function phaseText(phase: BugReportPhase): string {
  switch (phase.phase) {
    case "connecting":
      return t("chrome.report.connecting");
    case "waiting_for_check":
      return t("chrome.report.check");
    case "sending":
      return t("chrome.report.sending", {
        sent: formatSize(phase.sent),
        total: formatSize(phase.total),
      });
  }
}

function Sending({ phase, cancelling }: { phase: BugReportPhase; cancelling: boolean }) {
  const t = useT();
  const cancel = useBugReportStore((s) => s.cancelSend);
  const text = phaseText(phase);
  const done =
    phase.phase === "sending" ? Math.round((phase.sent / Math.max(phase.total, 1)) * 100) : null;
  return (
    <DialogFrame
      title={t("chrome.report.open")}
      bodyClassName="report-form"
      actions={
        // A disabled button would lose the focus, and a held Enter that sent must not cancel.
        <button
          type="button"
          autoFocus
          aria-disabled={cancelling}
          onKeyDown={dropRepeat}
          onClick={() => void cancel()}
        >
          {t(cancelling ? "chrome.report.cancelling" : "chrome.report.cancel")}
        </button>
      }
    >
      <div
        className={done === null ? "progress-bar indeterminate" : "progress-bar"}
        role="progressbar"
        aria-label={text}
        aria-valuenow={done ?? undefined}
      >
        <div className="progress-fill" style={done === null ? undefined : { width: `${done}%` }} />
      </div>
      <p>{text}</p>
    </DialogFrame>
  );
}

function Sent({ number, missing }: Omit<Extract<BugReportStage, { at: "sent" }>, "at">) {
  const t = useT();
  const files = useBugReportStore((s) => s.files);
  const error = useBugReportStore((s) => s.error);
  const copied = useBugReportStore((s) => s.copied);
  const copy = useBugReportStore((s) => s.copy);
  const close = useBugReportStore((s) => s.closeReport);
  return (
    <DialogFrame
      title={t("chrome.report.thanks")}
      bodyClassName="report-form"
      actions={
        <button type="button" className="primary" autoFocus onClick={close}>
          {t("chrome.report.close")}
        </button>
      }
    >
      <div role="status">
        <p>
          {t("chrome.report.number")} <strong className="report-number">{number}</strong>{" "}
          <button type="button" onClick={() => void copy()}>
            {t(copied ? "chrome.report.copied" : "chrome.report.copy")}
          </button>
        </p>
        <p>{t("chrome.report.number_use")}</p>
        {missing.length > 0 && (
          <div className="warn">
            {t("chrome.report.missing")}
            <ul>
              {missing.map(({ kind, reason }) => (
                <li key={kind}>{t(MISSING_LINES[reason], { file: fileName(files, kind) })}</li>
              ))}
            </ul>
          </div>
        )}
      </div>
      {error !== null && <p className="warn">{error}</p>}
    </DialogFrame>
  );
}

function fileName(files: readonly BugReportFile[] | null, kind: BugReportFileKind): string {
  return files?.find((file) => file.kind === kind)?.name ?? t(FILE_LABELS[kind]);
}
