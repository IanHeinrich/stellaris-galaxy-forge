/** Events the Rust side emits; their names come from `src/generated/shell.ts`. */
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { BugReportPhase } from "../generated/BugReportPhase";
import type { DocumentChanged } from "../generated/DocumentChanged";
import type { GameDataChanged } from "../generated/GameDataChanged";
import type { Progress } from "../generated/Progress";
import type { UpdateProgress } from "../generated/UpdateProgress";
import {
  BUG_REPORT_EVENT,
  CRASHED_EVENT,
  DAMAGE_FOUND_EVENT,
  DOCUMENT_CHANGED_EVENT,
  GAME_DATA_CHANGED_EVENT,
  KNOWN_PROBLEMS_CHANGED_EVENT,
  LINK_EVENT,
  PROGRESS_EVENT,
  UPDATE_PROGRESS_EVENT,
} from "../generated/shell";

/** Subscribe to load/save progress; resolves to the unsubscribe function. */
export function onProgress(handler: (p: Progress) => void): Promise<UnlistenFn> {
  return listen<Progress>(PROGRESS_EVENT, (e) => handler(e.payload));
}

/** Subscribe to rebuilt registries and to the auto-reload watcher pausing or resuming. */
export function onGameDataChanged(
  handler: (changed: GameDataChanged) => void,
): Promise<UnlistenFn> {
  return listen<GameDataChanged>(GAME_DATA_CHANGED_EVENT, (e) => handler(e.payload));
}

/** Subscribe to the open document's file changing on disk, other than by the app's own save. */
export function onDocumentChanged(
  handler: (changed: DocumentChanged) => void,
): Promise<UnlistenFn> {
  return listen<DocumentChanged>(DOCUMENT_CHANGED_EVENT, (e) => handler(e.payload));
}

/** Subscribe to more of the open save turning out to be damaged than its issues say. */
export function onDamageFound(handler: () => void): Promise<UnlistenFn> {
  return listen(DAMAGE_FOUND_EVENT, () => handler());
}

/** Subscribe to the edits known to be broken changing, after which any edit may be refused anew. */
export function onKnownProblemsChanged(handler: () => void): Promise<UnlistenFn> {
  return listen(KNOWN_PROBLEMS_CHANGED_EVENT, () => handler());
}

/** Subscribe to the shell crashing in a way the app lives on from. */
export function onCrashed(handler: () => void): Promise<UnlistenFn> {
  return listen(CRASHED_EVENT, () => handler());
}

/** Subscribe to a `galaxyforge://` link being opened, which `takeLink` then takes. */
export function onLink(handler: () => void): Promise<UnlistenFn> {
  return listen(LINK_EVENT, () => handler());
}

/** Subscribe to the download an install drives; resolves to the unsubscribe function. */
export function onUpdateProgress(handler: (p: UpdateProgress) => void): Promise<UnlistenFn> {
  return listen<UpdateProgress>(UPDATE_PROGRESS_EVENT, (e) => handler(e.payload));
}

/** Subscribe to how far a bug report on its way has got; resolves to the unsubscribe function. */
export function onBugReportPhase(handler: (phase: BugReportPhase) => void): Promise<UnlistenFn> {
  return listen<BugReportPhase>(BUG_REPORT_EVENT, (e) => handler(e.payload));
}
