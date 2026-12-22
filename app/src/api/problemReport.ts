/**
 * Reporting a problem, and what the shell knows of a crash.
 * Command and argument names match `app/src-tauri/src/commands/`.
 */
import { invoke } from "./invoke";

/** The report a player can copy, as plain text; `language` is the one the app shows. */
export function problemReport(language: string): Promise<string> {
  return invoke<string>("problem_report", { language });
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
