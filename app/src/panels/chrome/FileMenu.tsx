import { documentCapabilities } from "../../lib/capabilities";
import { DOCUMENT_KINDS, isPaintTarget } from "../../lib/documentKinds";
import { shortcutLabel } from "../../lib/keys";
import { recentLine, recentTitle } from "../../lib/openRows";
import { isUnder } from "../../lib/paths";
import { PREPARE_MENU_ITEM } from "../../lib/scenario/prepareCopy";
import { closeDocument, save, saveAs } from "../../store/commands";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import {
  showFileBackups,
  showOpenScreen,
  useOpenScreenStore,
} from "../../store/file/openScreenStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { usePrepareStore } from "../../store/prepareStore";
import { useT } from "../../store/app/languageStore";
import { useRecentsStore, type RecentDoc } from "../../store/file/recentsStore";
import { formatWhen } from "../../lib/text";
import "./chrome.css";
import { Menu, MenuItem } from "./Menu";

const RECENT = 4;

/** The documents opened last, either kind, straight back to the file. */
function RecentDocs({ onOpen }: { onOpen: (doc: RecentDoc) => void }) {
  const recents = useRecentsStore((s) => s.recents);
  const t = useT();
  if (recents.length === 0) return null;
  const shown = [...recents].sort((a, b) => b.openedAt - a.openedAt).slice(0, RECENT);

  return (
    <>
      <div className="menu-section">{t("chrome.file.recent")}</div>
      {shown.map((doc) => (
        <button
          key={doc.path}
          type="button"
          role="menuitem"
          className="menu-item"
          title={`${doc.path}
${recentLine(doc)}`}
          onClick={() => onOpen(doc)}
        >
          <span className="menu-file">{recentTitle(doc)}</span>
          <span className="menu-detail muted">
            {t("chrome.file.recent_detail", {
              kind: DOCUMENT_KINDS[doc.kind].inLine,
              when: formatWhen(doc.openedAt / 1000),
            })}
          </span>
        </button>
      ))}
      <div className="menu-rule" />
    </>
  );
}

/** Every file action, for the open menu: `dismiss` closes it once a command is taken. */
export function FileMenuItems({ dismiss }: { dismiss: () => void }) {
  const t = useT();
  const status = useFileSessionStore((s) => s.status);
  const dirty = useFileSessionStore((s) => s.dirty);
  const requestOpen = useFileSessionStore((s) => s.requestOpen);
  const listings = useOpenScreenStore((s) => s.scenarios);
  const reload = useFileSessionStore((s) => s.reload);
  const exportScenario = useFileSessionStore((s) => s.exportScenario);
  const pickAndOpen = useFileSessionStore((s) => s.pickAndOpen);
  const paintTarget = useFileSessionStore((s) => isPaintTarget(s.kind));
  const capabilities = useFileSessionStore(documentCapabilities);
  const path = useFileSessionStore((s) => s.path);
  const copy = useFileSessionStore((s) => s.copy !== null);
  const saveIntoPaintMod = useFileSessionStore((s) => s.saveIntoPaintMod);
  const modKnown = usePaintModStore((s) => s.known);
  const paintDir = usePaintModStore((s) => s.paintMod?.scenarios_dir ?? null);
  const showScenarioDialog = useLayoutStore((s) => s.showScenarioDialog);
  const revealPrepare = usePrepareStore((s) => s.reveal);
  const open = status === "ready";
  const modMissing = modKnown && paintDir === null;
  const inPaintMod = path !== null && paintDir !== null && isUnder(path, paintDir);

  return (
    <>
      <RecentDocs
        onOpen={(doc) => {
          dismiss();
          void requestOpen(doc.path, { listings });
        }}
      />
      <MenuItem
        label={t("chrome.file.new_scenario")}
        dismiss={dismiss}
        onClick={showScenarioDialog}
      />
      <MenuItem
        label={t("chrome.file.open")}
        shortcut={shortcutLabel("open")}
        dismiss={dismiss}
        onClick={showOpenScreen}
      />
      <MenuItem
        label={t("chrome.file.reload")}
        disabled={!open || path === null}
        dismiss={dismiss}
        onClick={reload}
      />
      {open && path !== null && (
        <MenuItem label={t("chrome.file.backups")} dismiss={dismiss} onClick={showFileBackups} />
      )}
      <div className="menu-rule" />
      <MenuItem
        label={t("chrome.file.save")}
        shortcut={shortcutLabel("save")}
        disabled={!open || (!dirty && !copy)}
        dismiss={dismiss}
        onClick={save}
      />
      <MenuItem
        label={t("chrome.file.save_as")}
        shortcut={shortcutLabel("saveAs")}
        disabled={!open}
        dismiss={dismiss}
        onClick={saveAs}
      />
      <MenuItem
        label={t("chrome.file.save_into_paint_mod")}
        disabled={!open || !paintTarget || paintDir === null || inPaintMod}
        title={modMissing ? t("chrome.file.subscribe_first") : undefined}
        dismiss={dismiss}
        onClick={saveIntoPaintMod}
      />
      <MenuItem
        label={t("chrome.file.export_scenario")}
        disabled={!open || !capabilities.export}
        dismiss={dismiss}
        onClick={exportScenario}
      />
      <MenuItem
        label={t("chrome.file.open_save_as_scenario")}
        dismiss={dismiss}
        onClick={() => pickAndOpen("scenario")}
      />
      <MenuItem
        label={t(PREPARE_MENU_ITEM)}
        disabled={!open || !capabilities.prepare}
        dismiss={dismiss}
        onClick={() => void revealPrepare()}
      />
      <MenuItem
        label={t("chrome.file.close")}
        shortcut={shortcutLabel("close")}
        disabled={!open}
        dismiss={dismiss}
        onClick={closeDocument}
      />
    </>
  );
}

/** The one place for file actions: open, reload, save, save as, export and close. */
export function FileMenu() {
  const saving = useFileSessionStore((s) => s.saving);
  const startup = useGameDataStore((s) => s.startup);
  const t = useT();
  return (
    <Menu label={t("chrome.menu.file")} disabled={saving || startup === "setup"}>
      {(dismiss) => <FileMenuItems dismiss={dismiss} />}
    </Menu>
  );
}
