import { useSystemNames } from "../../store/browserRows";
import { backToGalaxy, rollAgain } from "../../store/commands";
import type { MessageKey } from "../../lib/i18n";
import { useT } from "../../store/app/languageStore";
import { useCanRollAgain } from "../../store/sceneStore";
import "./chrome.css";
import "./tools/tools.css";
import "../panels.css";

/** What Roll again says it does, on its button and in the View menu. */
export const ROLL_AGAIN_TITLE: MessageKey = "chrome.view.roll_again_title";

/**
 * "Galaxy › Sol" over the map's top-left corner while a system is shown; Galaxy leaves it. A
 * system drawn as a roll of its initializer has Roll again after its name.
 */
export function SceneCrumb({ system }: { system: number }) {
  const t = useT();
  const rollable = useCanRollAgain();
  const [name] = useSystemNames([system]);
  return (
    <nav className="tool-options scene-crumb pop-surface" aria-label={t("chrome.scene.label")}>
      <button type="button" className="link" onClick={backToGalaxy}>
        {t("chrome.scene.galaxy")}
      </button>
      <span className="sep" aria-hidden="true">
        ›
      </span>
      <span className="here">{name}</span>
      {rollable && (
        <>
          <span className="sep" aria-hidden="true">
            ·
          </span>
          <button type="button" className="link" title={t(ROLL_AGAIN_TITLE)} onClick={rollAgain}>
            {t("chrome.view.roll_again")}
          </button>
        </>
      )}
    </nav>
  );
}
