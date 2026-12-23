/**
 * In-app updates: what the endpoint offers, and replacing the running copy with it.
 * Command and argument names match `app/src-tauri/src/commands/update.rs`.
 */
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "./invoke";
import type { UpdateCheck } from "../generated/UpdateCheck";

export {
  BUG_REPORTS_URL,
  GUIDE_URL,
  ISSUES_URL,
  RELEASES_URL,
  WORKSHOP_URL,
} from "../generated/shell";

/** Ask the endpoint what it offers, and park what it answers for `downloadUpdate`. */
export function checkForUpdate(): Promise<UpdateCheck> {
  return invoke<UpdateCheck>("check_for_update");
}

/**
 * Download the parked update and check its signature, emitting `sgf://update-progress` as it
 * goes. The backend keeps what it downloaded, so asking again for the same version resolves at once.
 */
export function downloadUpdate(): Promise<void> {
  return invoke<void>("download_update");
}

/**
 * Run the downloaded update. The installer ends this process on Windows and the app restarts
 * elsewhere, so it normally never resolves; it rejects when the handover fails.
 */
export function installUpdate(): Promise<void> {
  return invoke<void>("install_update");
}

/**
 * Whether the shell may download and use the list of edits known to be broken. It asks for
 * nothing until told; a change of the list emits `sgf://known-problems-changed`.
 */
export function allowKnownProblems(allowed: boolean): Promise<void> {
  return invoke<void>("allow_known_problems", { allowed });
}

/** The running copy's own version, as its bundle declares it. */
export function appVersion(): Promise<string> {
  return getVersion();
}
