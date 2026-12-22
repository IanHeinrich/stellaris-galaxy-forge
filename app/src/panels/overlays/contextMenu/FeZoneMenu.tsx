import { linkSelectedLabel, takesCustomLinks, USE_NEAREST_LABEL } from "../../../lib/feLinks";
import { useSystemNames } from "../../../store/browserRows";
import { useT } from "../../../store/languageStore";
import { useEditorStore } from "../../../store/editorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";
import { useSelected, useZoneLink } from "./menuState";

/** The menu on a fallen empire zone's ring: its anchor, its links and its removal. */
export function FeZoneMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "feZone" }>;
  frame: Frame;
}) {
  const t = useT();
  const setFeZone = useEditorStore((s) => s.setFeZone);
  const select = useEditorStore((s) => s.select);
  const resetFeLinks = useEditorStore((s) => s.resetFeLinks);
  const systems = useGalaxyStore((s) => s.systems);
  const { selected, selectedName } = useSelected();
  const linkItem = useZoneLink();
  const [name] = useSystemNames([target.anchor]);

  const anchor = systems.get(target.anchor);
  const link = linkItem(anchor, selected);
  const custom = anchor !== undefined && takesCustomLinks(anchor);
  return (
    <MenuFrame {...frame} label={t("overlays.menu.fe_zone_of", { name })}>
      <div className="context-menu-header">{t("overlays.menu.fe_zone")}</div>
      <MenuItem sends="SetFeZone" run={() => setFeZone(target.anchor, null)}>
        {t("overlays.menu.remove_fe_zone")}
      </MenuItem>
      <MenuItem run={() => select(target.anchor)}>{t("overlays.menu.select", { name })}</MenuItem>
      {link !== null && (
        <MenuItem className="context-menu-separated" sends="SetFeLinks" run={link.run}>
          {linkSelectedLabel(link.change, selectedName)}
        </MenuItem>
      )}
      {custom && (
        <MenuItem
          className={link === null ? "context-menu-separated" : undefined}
          sends="SetFeLinks"
          run={() => resetFeLinks(target.anchor)}
        >
          {t(USE_NEAREST_LABEL)}
        </MenuItem>
      )}
    </MenuFrame>
  );
}
