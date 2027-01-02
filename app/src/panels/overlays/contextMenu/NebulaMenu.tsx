import { useEditorStore } from "../../../store/editorStore";
import { useT } from "../../../store/app/languageStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { removeNebula } from "../../../store/editor/nebulaEdits";
import { focusNebulaRadius, nebulaLabel } from "../../nebula";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

/** The menu on a nebula: its radius and its removal. */
export function NebulaMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "nebula" }>;
  frame: Frame;
}) {
  const t = useT();
  const selectNebula = useEditorStore((s) => s.selectNebula);
  const name = nebulaLabel(target.index);
  return (
    <MenuFrame {...frame} label={name}>
      <div className="context-menu-header">{name}</div>
      <MenuItem
        run={() => {
          selectNebula(target.index);
          focusNebulaRadius();
        }}
      >
        {t("overlays.menu.set_radius")}
      </MenuItem>
      <MenuItem className="context-menu-separated" run={() => removeNebula(target.index)}>
        {t("overlays.menu.delete_nebula")}
      </MenuItem>
    </MenuFrame>
  );
}
