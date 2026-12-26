/**
 * Opening script files in the user's editor, and the app's own links in the browser.
 * Command and argument names match `app/src-tauri/src/commands/editors.rs`.
 */
import { invoke } from "./invoke";
import type { EditorChoices } from "../generated/EditorChoices";
import type { EditorPick } from "../generated/EditorPick";
import type { OpenedFile } from "../generated/OpenedFile";
import type { WorkshopLinks } from "../generated/WorkshopLinks";

/** Calls `open_script`: open a file with the system default, or show it in its folder. The command's doc says which files it opens. */
export function openScript(path: string, reveal: boolean): Promise<void> {
  return invoke<void>("open_script", { path, reveal });
}

/** Calls `editor_choices`: the editors on this machine, the program picked for Other…, and whether Steam replaces `path`. */
export function editorChoices(path: string): Promise<EditorChoices> {
  return invoke<EditorChoices>("editor_choices", { path });
}

/**
 * Calls `choose_editor_program`: ask for the program Other… opens files with, in a dialog titled
 * `title` whose list of programs is called `programs`; its name, or null when cancelled.
 */
export function chooseEditorProgram(title: string, programs: string): Promise<string | null> {
  return invoke<string | null>("choose_editor_program", { title, programs });
}

/** Calls `answer_editor_chooser`: the chooser's answer, `editor` or null when cancelled. */
export function answerEditorChooser(editor: EditorPick | null): Promise<void> {
  return invoke<void>("answer_editor_chooser", { editor });
}

/** Calls `open_in_editor`: open a file `openScript` would open in `editor`, at `line` or its top when null. */
export function openInEditor(
  path: string,
  line: number | null,
  editor: EditorPick,
): Promise<OpenedFile> {
  return invoke<OpenedFile>("open_in_editor", { path, line, editor });
}

/** Calls `workshop_links`: the Steam Workshop pages the app links to. */
export function workshopLinks(): Promise<WorkshopLinks> {
  return invoke<WorkshopLinks>("workshop_links");
}

/** Calls `open_url`: open one of the app's own links in the user's browser. The command's doc says which it opens. */
export function openUrl(url: string): Promise<void> {
  return invoke<void>("open_url", { url });
}
