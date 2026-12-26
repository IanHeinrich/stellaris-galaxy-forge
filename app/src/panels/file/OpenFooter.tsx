import type { ReactNode } from "react";
import { footerOpens, type FooterOpen, type OpenLists, type Row } from "../../lib/openRows";
import { useT } from "../../store/app/languageStore";
import { useOpenScreenStore } from "../../store/file/openScreenStore";
import { usePaintModStore } from "../../store/file/paintModStore";
import { OPEN_KEYS } from "./openKeys";

/** The open screen's buttons: New scenario and Browse, then the ones that open the selection. */
export function OpenFooter({
  row,
  lists,
  idle,
  primary,
  onNewScenario,
  onBrowse,
  onAsScenario,
  children,
}: {
  row: Row | undefined;
  lists: OpenLists;
  idle: boolean;
  /** Whether Open is the screen's one primary button: not while the latest save card, with its own, is selected. */
  primary: boolean;
  onNewScenario: () => void;
  onBrowse: () => void;
  onAsScenario: (path: string) => void;
  children?: ReactNode;
}) {
  const t = useT();
  const paintMod = usePaintModStore((s) => s.paintMod);
  const sheet = useOpenScreenStore((s) => s.sheet);
  const setSheet = useOpenScreenStore((s) => s.setSheet);
  const footer = footerOpens(row, lists, paintMod);
  const open = (target: FooterOpen | null) => {
    if (!idle) return;
    if (target?.mode === "scenario") onAsScenario(target.path);
    else if (target) void useOpenScreenStore.getState().open(target.path, target.mode);
  };
  return (
    <div className="dialog-foot">
      <div className="open-actions">
        <button type="button" onClick={onNewScenario}>
          {t("file.open_footer.new_scenario")}
        </button>
        <button type="button" onClick={onBrowse}>
          {t("file.open_footer.browse")}
        </button>
        <button
          type="button"
          className="open-details-button"
          aria-expanded={sheet}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => setSheet(!sheet)}
        >
          {t("file.open_footer.details")}
        </button>
        <span className="spacer" />
        {footer.asScenario && (
          <button
            type="button"
            title={t("file.open_footer.as_scenario_title", { key: OPEN_KEYS.asScenario.label })}
            aria-disabled={!idle}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => open(footer.asScenario)}
          >
            {t("file.open_footer.as_scenario")}
          </button>
        )}
        {footer.forPaint && (
          <button
            type="button"
            title={t("file.open_footer.for_paint_title")}
            aria-disabled={!idle}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => {
              if (footer.forPaint && idle) {
                void useOpenScreenStore.getState().open(footer.forPaint, "save", true);
              }
            }}
          >
            {t("file.open_footer.for_paint")}
          </button>
        )}
        <button
          type="button"
          className={primary ? "primary" : undefined}
          title={t("file.open_footer.open_title", { key: OPEN_KEYS.open.label })}
          aria-disabled={footer.open === null || !idle}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => open(footer.open)}
        >
          {t("file.open_footer.open")}
        </button>
      </div>
      {children}
    </div>
  );
}
