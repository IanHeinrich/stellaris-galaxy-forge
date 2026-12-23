/**
 * Reporting a bug, and what the shell knows of a crash.
 * Command and argument names match `app/src-tauri/src/commands/`.
 */
import type { BugReportFile } from "../generated/BugReportFile";
import type { BugReportForm } from "../generated/BugReportForm";
import type { BugReportOutcome } from "../generated/BugReportOutcome";
import { folderArgs, type ChosenFolders } from "./folders";
import { invoke } from "./invoke";

/** The report a player can copy, as plain text; `language` is the one the app shows. */
export function bugReport(language: string): Promise<string> {
  return invoke<string>("bug_report", { language });
}

/** The files there are to send with the report, Stellaris's error log among them. */
export function bugReportFiles(folders: ChosenFolders): Promise<BugReportFile[]> {
  return invoke<BugReportFile[]>("bug_report_files", folderArgs(folders));
}

/** Send the report, following it with `onBugReportPhase`; resolves to how it ended. */
export function sendBugReport(
  form: BugReportForm,
  folders: ChosenFolders,
): Promise<BugReportOutcome> {
  return invoke<BugReportOutcome>("send_bug_report", { form, ...folderArgs(folders) });
}

/** Stop the report on its way; `sendBugReport` then resolves to what the server has. */
export function cancelBugReport(): Promise<void> {
  return invoke<void>("cancel_bug_report");
}

/** Whether a `galaxyforge://` link asks for the bug report form: true once for each. */
export function takeLink(): Promise<boolean> {
  return invoke<boolean>("take_link");
}

/** Whether the previous run crashed; true only the first time it is asked. */
export function crashedLastTime(): Promise<boolean> {
  return invoke<boolean>("crashed_last_time");
}

/** Whether the app crashed while changing the open document, which may be left half changed. */
export function editCrashed(): Promise<boolean> {
  return invoke<boolean>("edit_crashed");
}

/** Open the folder the logs are in. */
export function openLogFolder(): Promise<void> {
  return invoke<void>("open_log_folder");
}

/** Open a new GitHub issue in the user's browser, its headings filled in. */
export function openNewIssue(): Promise<void> {
  return invoke<void>("open_new_issue");
}
