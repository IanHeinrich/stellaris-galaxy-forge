/**
 * The open document's lifecycle: opening, saving, undoing and applying edits.
 * Command and argument names match `app/src-tauri/src/commands/session.rs`.
 */
import { invoke } from "./invoke";
import type { DocumentChanged } from "../generated/DocumentChanged";
import type { DocumentKind } from "../generated/DocumentKind";
import type { EditResult } from "../generated/EditResult";
import type { ExportReport } from "../generated/ExportReport";
import type { ExportResult } from "../generated/ExportResult";
import type { GalaxyView } from "../generated/GalaxyView";
import type { Issue } from "../generated/Issue";
import type { KnownProblems } from "../generated/KnownProblems";
import type { ModelUse } from "../generated/ModelUse";
import type { MessageRef } from "../generated/MessageRef";
import type { Op } from "../generated/Op";
import type { OpenResult } from "../generated/OpenResult";
import type { SaveReply } from "../generated/SaveReply";
import type { SaveResult } from "../generated/SaveResult";
import type { ScenarioProfile } from "../generated/ScenarioProfile";
import type { TurnedOffEdit } from "../generated/TurnedOffEdit";

/** Which kind of document the file at `path` holds, read from its bytes, whatever its extension. */
export function documentKind(path: string): Promise<DocumentKind> {
  return invoke<DocumentKind>("document_kind", { path });
}

/** Open a save or a scenario script as the session; emits `sgf://progress` while it loads. */
export function openDocument(path: string): Promise<OpenResult> {
  return invoke<OpenResult>("open_document", { path });
}

/** Open the save at `path` as a new, unsaved scenario holding its galaxy; the save is untouched. */
export function openAsScenario(path: string, profile: ScenarioProfile): Promise<OpenResult> {
  return invoke<OpenResult>("open_as_scenario", { path, profile });
}

/** Start an empty, unsaved scenario; `radius` sizes the canvas until systems give it an extent, `coreRadius` is written to the file. */
export function newScenario(
  name: string,
  radius: number,
  coreRadius: number,
  profile: ScenarioProfile,
): Promise<OpenResult> {
  return invoke<OpenResult>("new_scenario", { name, radius, coreRadius, profile });
}

/** Write the open save's galaxy as a scenario script at `path`; the session stays as it is. */
export function exportScenario(path: string, profile: ScenarioProfile): Promise<ExportResult> {
  return invoke<ExportResult>("export_scenario", { path, profile });
}

/** What exporting the open save under `profile` would report, without writing anything. */
export function previewExport(profile: ScenarioProfile): Promise<ExportReport> {
  return invoke<ExportReport>("preview_export", { profile });
}

/** The open document's galaxy as it stands, its stars drawn as the loaded game data says. */
export function getGalaxy(): Promise<GalaxyView> {
  return invoke<GalaxyView>("get_galaxy");
}

/** The open document's issues as they stand; see the `get_issues` command. */
export function getIssues(): Promise<Issue[]> {
  return invoke<Issue[]>("get_issues");
}

/** Build the details projection so search also finds planets and fleets. */
export function warmDetails(): Promise<Issue[]> {
  return invoke<Issue[]>("warm_details");
}

/** Whether the open save has parts in a shape the editor doesn't know; the log says which. */
export function saveIsUnfamiliar(): Promise<boolean> {
  return invoke<boolean>("save_is_unfamiliar");
}

/** Every megastructure, starbase and planet of the open save, with what picks its model. */
export function getModelUses(): Promise<ModelUse[]> {
  return invoke<ModelUse[]>("get_model_uses");
}

/** Why `op` would be refused, or null when it would apply; the session is left as it was. */
export function checkOp(op: Op): Promise<MessageRef | null> {
  return invoke<MessageRef | null>("check_op", { op });
}

/** What the history would say of `op`: the `describe_op` command. Rejects with the refusal, as `check_op` words it. */
export function describeOp(op: Op): Promise<MessageRef> {
  return invoke<MessageRef>("describe_op", { op });
}

/** The edits known to be broken for the open document, and whether its Stellaris version is newer than any checked. */
export function knownProblems(): Promise<KnownProblems> {
  return invoke<KnownProblems>("known_problems");
}

/** The edits made since the document was last saved that are turned off now. */
export function turnedOffEdits(): Promise<TurnedOffEdit[]> {
  return invoke<TurnedOffEdit[]>("turned_off_edits");
}

/** Apply one edit to the session. Rejects with `SgfError` (kind `op`) when a precondition fails. */
export function applyOp(op: Op): Promise<EditResult> {
  return invoke<EditResult>("apply_op", { op });
}

/** Undo the last edit; resolves null when there is nothing to undo. */
export function undo(): Promise<EditResult | null> {
  return invoke<EditResult | null>("undo");
}

/** Redo the last undone edit; resolves null when there is nothing to redo. */
export function redo(): Promise<EditResult | null> {
  return invoke<EditResult | null>("redo");
}

/**
 * Read the open document's file again as the session. Unless `discard`, refuses while the
 * document has unsaved changes.
 */
export function reloadDocument(discard = false): Promise<OpenResult> {
  return invoke<OpenResult>("reload_document", { discard });
}

/** How the open document's file stands on disk; null while it is as opened or last saved. */
export function checkDocumentOnDisk(): Promise<DocumentChanged | null> {
  return invoke<DocumentChanged | null>("check_document_on_disk");
}

export function closeDocument(): Promise<void> {
  return invoke<void>("close_document");
}

/**
 * Save the session to its current path; emits `sgf://progress` while it writes. Rejects with
 * `SgfError` (kind `changed_on_disk`) when something else wrote the file since it was opened or
 * last saved; `force` writes over it, keeping that version as the backup. Answers with the links
 * the edits broke when they held the save back; `acceptMismatches` writes the ones not known to
 * break the game. `spare` is a backup about to be opened, which making room for the new one leaves.
 */
export function save(
  force = false,
  acceptMismatches = false,
  spare: string | null = null,
): Promise<SaveReply> {
  return invoke<SaveReply>("save", { force, acceptMismatches, spare });
}

/**
 * Save the session to a new path; emits `sgf://progress` while it writes. A path that is the
 * session's own file is refused, and forced, as `save` is, and so are links the edits broke.
 * `spare` is as `save` takes it.
 */
export function saveAs(
  path: string,
  force = false,
  acceptMismatches = false,
  spare: string | null = null,
): Promise<SaveReply> {
  return invoke<SaveReply>("save_as", { path, force, acceptMismatches, spare });
}

/** Calls `save_copy`: writes a copy to `path`, whatever is wrong with it; emits `sgf://progress`. */
export function saveCopy(path: string): Promise<SaveResult> {
  return invoke<SaveResult>("save_copy", { path });
}

/** The process id of the running Stellaris, which can save over the file being saved; null when it isn't running. Rejects when that can't be told. */
export function stellarisPid(): Promise<number | null> {
  return invoke<number | null>("stellaris_pid");
}
