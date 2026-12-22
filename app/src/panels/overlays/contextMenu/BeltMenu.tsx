import { useSystemNames } from "../../../store/browserRows";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { backToGalaxy } from "../../../store/commands";
import { useT } from "../../../store/languageStore";
import { applyGeometry, useSystemGeometry } from "../../../store/systemGeometry";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

/** The menu on a belt's handle in the system view: remove the belt, and the way out. */
export function BeltMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "belt" }>;
  frame: Frame;
}) {
  const t = useT();
  const [name] = useSystemNames([target.system]);
  const { editing, layout } = useSystemGeometry(target.system);
  const removable = editing.belts && layout.belts[target.index] !== undefined;
  const remove = () =>
    applyGeometry({ kind: "removeBelt", system: target.system, index: target.index });
  return (
    <MenuFrame {...frame} label={name}>
      <div className="context-menu-header">{name}</div>
      {removable && (
        <MenuItem sends="RemoveBelt" run={remove}>
          {t("overlays.menu.remove_belt")}
        </MenuItem>
      )}
      <MenuItem run={backToGalaxy} className={removable ? "context-menu-separated" : undefined}>
        {t("overlays.menu.back_to_galaxy")}
      </MenuItem>
    </MenuFrame>
  );
}
