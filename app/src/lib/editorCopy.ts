/** The words of the Open buttons, the editor chooser and the editor setting. */

import { t, type MessageKey } from "./i18n";

/** An Open button's label before an editor is remembered, or with the system default. */
export const OPEN_FILE: MessageKey = "edits.editor.open_file";

/** An Open button's tooltip while the open scenario has unsaved edits, so it opens at the top. */
export const SAVE_TO_OPEN_AT_LINE: MessageKey = "edits.editor.save_to_open_at_line";

/** The chooser's title. */
export const CHOOSER_TITLE: MessageKey = "edits.editor.chooser_title";

/** The chooser's entry for whatever the system opens a file with. */
export const SYSTEM_DEFAULT: MessageKey = "edits.editor.system_default";

/** The chooser's entry for a program the user picks. */
export const OTHER_EDITOR: MessageKey = "edits.editor.other";

/** The chooser's checkbox, ticked by default. */
export const REMEMBER_CHOICE: MessageKey = "edits.editor.remember_choice";

/** What the chooser and the status bar say for a file of the game or of a Workshop mod. */
export const STEAM_REPLACES: MessageKey = "edits.editor.steam_replaces";

/** What Other… says before a program is picked. */
export const NO_PROGRAM: MessageKey = "edits.editor.no_program";

/** The hint under the arguments of the program the user picked; `{file}` and `{line}` are shown as typed. */
export const ARGS_HINT: MessageKey = "edits.editor.args_hint";

/** An Open button's label: the remembered editor's name, else "Open file". */
export function openLabel(remembered: string | null): string {
  return remembered === null ? t(OPEN_FILE) : t("edits.editor.open_in", { editor: remembered });
}

/** The status bar's line when the editor would not start. */
export function fellBackNotice(editor: string | null): string {
  return editor === null
    ? t("edits.editor.fell_back_unnamed")
    : t("edits.editor.fell_back", { editor });
}

/** The Help menu's line saying where script files open. */
export function editorSettingNote(
  choice: { name: string | null; remember: boolean } | null,
): string {
  if (choice === null || !choice.remember) return t("edits.editor.setting_asks");
  return choice.name === null
    ? t("edits.editor.setting_opens_default")
    : t("edits.editor.setting_opens_in", { editor: choice.name });
}
