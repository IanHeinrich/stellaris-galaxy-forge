import { shortcutLabel } from "../../lib/keys";
import { backToGalaxy, fitAll, fitSelected, rollAgain } from "../../store/commands";
import { useEditorStore } from "../../store/editorStore";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { useT } from "../../store/app/languageStore";
import { useLayoutStore } from "../../store/app/layoutStore";
import { useMapChromeStore } from "../../store/mapChromeStore";
import {
  canEnterSystem,
  useCanRollAgain,
  useSceneStore,
  useSceneSystem,
} from "../../store/sceneStore";
import "./chrome.css";
import { Menu, MenuItem } from "./Menu";
import { ROLL_AGAIN_TITLE } from "./SceneCrumb";

/** Every view command, for the open menu: `dismiss` closes it once a command is taken. */
export function ViewMenuItems({ dismiss }: { dismiss: () => void }) {
  const nothingSelected = useEditorStore(
    (s) => s.selection.length === 0 && s.selectedNebula === null,
  );
  const collapsed = useLayoutStore((s) => s.collapsed);
  const toggleDock = useLayoutStore((s) => s.toggleDock);
  const resetLayers = useMapChromeStore((s) => s.resetLayers);
  const enterable = useFileSessionStore(canEnterSystem);
  const selection = useEditorStore((s) => s.selection);
  const inSystem = useSceneSystem() !== null;
  const enterSystem = useSceneStore((s) => s.enterSystem);
  const rollable = useCanRollAgain();
  const t = useT();

  return (
    <>
      <MenuItem
        label={t("chrome.view.fit_all")}
        shortcut={shortcutLabel("fit")}
        dismiss={dismiss}
        onClick={fitAll}
      />
      <MenuItem
        label={t("chrome.view.fit_selection")}
        shortcut={shortcutLabel("fitSelection")}
        disabled={nothingSelected}
        dismiss={dismiss}
        onClick={fitSelected}
      />
      {inSystem ? (
        <>
          <MenuItem
            label={t("chrome.view.back_to_galaxy")}
            shortcut={shortcutLabel("clearSelection")}
            dismiss={dismiss}
            onClick={backToGalaxy}
          />
          {rollable && (
            <MenuItem
              label={t("chrome.view.roll_again")}
              title={t(ROLL_AGAIN_TITLE)}
              dismiss={dismiss}
              onClick={rollAgain}
            />
          )}
        </>
      ) : (
        enterable && (
          <MenuItem
            label={t("chrome.view.open_system_view")}
            shortcut={shortcutLabel("toggleSystemView")}
            disabled={selection.length !== 1}
            dismiss={dismiss}
            onClick={() => enterSystem(selection[0])}
          />
        )
      )}
      <div className="menu-rule" />
      <MenuItem
        label={collapsed ? t("chrome.view.show_dock") : t("chrome.view.hide_dock")}
        shortcut={shortcutLabel("toggleDock")}
        dismiss={dismiss}
        onClick={toggleDock}
      />
      <div className="menu-rule" />
      <MenuItem label={t("chrome.view.reset_layers")} dismiss={dismiss} onClick={resetLayers} />
    </>
  );
}

/** Framing the map, the dock, and putting the layers back as they started. */
export function ViewMenu() {
  const ready = useFileSessionStore((s) => s.status === "ready");
  const t = useT();
  return (
    <Menu label={t("chrome.menu.view")} disabled={!ready}>
      {(dismiss) => <ViewMenuItems dismiss={dismiss} />}
    </Menu>
  );
}
