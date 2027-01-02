import { documentCapabilities } from "../../lib/capabilities";
import { shortcutLabel } from "../../lib/keys";
import { deleteSelected, redo, selectAll, undo } from "../../store/commands";
import { nextRedo, nextUndo, useEditorStore } from "../../store/editorStore";
import { useT } from "../../store/app/languageStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { canDelete } from "../../store/editor/removalEdits";
import "./chrome.css";
import { Menu, MenuItem } from "./Menu";

/** Every edit command, for the open menu: `dismiss` closes it once a command is taken. */
export function EditMenuItems({ dismiss }: { dismiss: () => void }) {
  const undoEntry = useEditorStore(nextUndo);
  const redoEntry = useEditorStore(nextRedo);
  const capabilities = useFileSessionStore(documentCapabilities);
  const held = useGalaxyStore((s) => s.systems);
  const deletable = useEditorStore((s) => canDelete(s, capabilities, held));
  const t = useT();

  return (
    <>
      <MenuItem
        label={t("chrome.edit.undo")}
        shortcut={shortcutLabel("undo")}
        disabled={!undoEntry}
        title={undoEntry ? t("chrome.edit.undo_named", { edit: undoEntry.description }) : undefined}
        dismiss={dismiss}
        onClick={undo}
      />
      <MenuItem
        label={t("chrome.edit.redo")}
        shortcut={shortcutLabel("redo")}
        disabled={!redoEntry}
        title={redoEntry ? t("chrome.edit.redo_named", { edit: redoEntry.description }) : undefined}
        dismiss={dismiss}
        onClick={redo}
      />
      <div className="menu-rule" />
      <MenuItem
        label={t("chrome.edit.select_all")}
        shortcut={shortcutLabel("selectAll")}
        dismiss={dismiss}
        onClick={selectAll}
      />
      <MenuItem
        label={t("chrome.edit.delete")}
        shortcut={shortcutLabel("deleteSelection")}
        disabled={!deletable}
        dismiss={dismiss}
        onClick={deleteSelected}
      />
    </>
  );
}

/** Undo, redo, select all and delete, each beside its key. */
export function EditMenu() {
  const ready = useFileSessionStore((s) => s.status === "ready");
  const t = useT();
  return (
    <Menu label={t("chrome.menu.edit")} disabled={!ready}>
      {(dismiss) => <EditMenuItems dismiss={dismiss} />}
    </Menu>
  );
}
