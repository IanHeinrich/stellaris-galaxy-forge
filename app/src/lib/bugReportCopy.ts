import type { BugPlace } from "../generated/BugPlace";
import type { BugReportFailure } from "../generated/BugReportFailure";
import type { BugReportFileKind } from "../generated/BugReportFileKind";
import type { MissingReason } from "../generated/MissingReason";
import { t, type MessageKey } from "./i18n";

/** What each file a report can take along is. */
export const FILE_LABELS: Record<BugReportFileKind, MessageKey> = {
  log: "chrome.report.file.log",
  "previous-log": "chrome.report.file.previous_log",
  document: "chrome.report.file.document",
  backup: "chrome.report.file.backup",
  "game-log": "chrome.report.file.game_log",
};

export const PLACE_LABELS: Record<BugPlace, MessageKey> = {
  app: "chrome.report.in_app",
  game: "chrome.report.in_game",
};

/** Why a file didn't go with the report. */
export const MISSING_LINES: Record<MissingReason, MessageKey> = {
  too_large: "chrome.report.missing_reason.too_large",
  server_full: "chrome.report.missing_reason.server_full",
  cancelled: "chrome.report.missing_reason.cancelled",
  failed: "chrome.report.missing_reason.failed",
};

/** Why the report wasn't sent, and when to try again where waiting helps. */
export function failureText(failure: BugReportFailure): string {
  switch (failure.reason) {
    case "no_connection":
      return t("chrome.report.failure.no_connection");
    case "closed":
      return t("chrome.report.failure.closed");
    case "too_many_reports":
      return `${t("chrome.report.failure.too_many_reports")} ${retryText(failure.retry_after)}`;
    case "unavailable":
      return `${t("chrome.report.failure.unavailable")} ${retryText(failure.retry_after)}`;
    case "check_not_finished":
      return t("chrome.report.failure.check_not_finished");
    case "server_error":
      return t("chrome.report.failure.server_error");
  }
}

/** When to try again, `seconds` from now, rounded up so the wait is over by then. */
function retryText(seconds: number | null): string {
  if (seconds === null) return t("chrome.report.retry_later");
  const minutes = Math.max(1, Math.ceil(seconds / 60));
  if (minutes < 60) return t("chrome.report.retry_minutes", { n: minutes });
  return t("chrome.report.retry_hours", { n: Math.ceil(minutes / 60) });
}

/**
 * The report as the player posts it themselves: what they typed, then the shell's report. The
 * contact detail stays out, because the post is public.
 */
export function postedReport(
  form: { what: string; before: string; place: BugPlace | null },
  report: string | null,
): string {
  const typed: [MessageKey, string][] = [
    ["chrome.report.what", form.what.trim()],
    ["chrome.report.before", form.before.trim()],
    ["chrome.report.place", form.place === null ? "" : t(PLACE_LABELS[form.place])],
  ];
  const answered = typed
    .filter(([, text]) => text !== "")
    .map(([key, text]) => `${t(key)}\n${text}`);
  return [...answered, report ?? ""].filter((part) => part !== "").join("\n\n");
}
