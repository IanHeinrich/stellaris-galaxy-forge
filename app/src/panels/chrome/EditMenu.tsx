import { documentCapabilities } from "../../lib/capabilities";
import type { Sends } from "../../lib/knownProblems";
import { shortcutLabel } from "../../lib/keys";
import { deleteSelected, redo, selectAll, undo } from "../../store/commands";
import {
  deletableSelection,
  nextRedo,
  nextUndo,
  useEditorStore,
  type Deletable,
} from "../../store/editorStore";
import { useT } from "../../store/languageStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import "./chrome.css";
import { Menu, MenuItem } from "./Menu";

/** The op Delete sends for each kind of selection, given whether it is one system. */
const DELETES: Record<Deletable["kind"], (one: boolean) => Sends> = {
  nebula: () => "RemoveNebula",
  lane: () => "RemoveLane",
  systems: (one) => (one ? "RemoveSystem" : "RemoveSystems"),
  added: (one) => (one ? "RemoveSystem" : "RemoveSystems"),
  held: () => "DeleteSystem",
};

/** Every edit command, for the open menu: `dismiss` closes it once a command is taken. */
export function EditMenuItems({ dismiss }: { dismiss: () => void }) {
  const undoEntry = useEditorStore(nextUndo);
  const redoEntry = useEditorStore(nextRedo);
  const capabilities = useFileSessionStore(documentCapabilities);
  const held = useGalaxyStore((s) => s.systems);
  const deletable = useEditorStore((s) => deletableSelection(s, capabilities, held)?.kind ?? null);
  const one = useEditorStore((s) => s.selection.length === 1);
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
        disabled={deletable === null}
        sends={deletable && DELETES[deletable](one)}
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
