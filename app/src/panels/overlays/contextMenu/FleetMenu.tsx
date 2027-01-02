import { standsAlone } from "../../../lib/details/fleets";
import { entityName } from "../../../lib/names";
import { backToGalaxy } from "../../../store/commands";
import { useDetailsStore } from "../../../store/detailsStore";
import { useCanEdit } from "../../../store/fileSessionStore";
import { fleetEntry, useInspectorStore } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { useSceneStore } from "../../../store/sceneStore";
import { FLEET_SYSTEM_FIELD } from "../../inspector/entity/megastructures/FleetEdits";
import { DeleteItem } from "./DeleteItem";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

/**
 * The menu on a fleet in the system view, with its page and the way out, or on its row in an
 * inspector list: the way to the page's System field, and the fleet's deletion. On one of several
 * fleets selected in the view, both are of them all.
 */
export function FleetMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "fleet" | "fleetRow" }>;
  frame: Frame;
}) {
  const t = useT();
  const { system, id } = target;
  const inScene = target.kind === "fleet";
  const openFromMap = useInspectorStore((s) => s.openFromMap);
  const openFieldFromMap = useInspectorStore((s) => s.openFieldFromMap);
  const fleet = useDetailsStore((s) =>
    s.details.get(system)?.fleets_present.find((f) => f.id === id),
  );
  const editable = useCanEdit("edit_fleets") && fleet !== undefined && standsAlone(fleet);
  const selection = useSceneStore((s) => s.fleetSelection);
  const picked =
    inScene && selection !== null && selection.ids.length > 1 && selection.ids.includes(id)
      ? selection.ids
      : null;
  const name = fleet === undefined ? undefined : entityName("fleet", fleet);
  const show = (open: typeof openFromMap) => {
    if (name === undefined) return;
    if (inScene) useSceneStore.getState().clearPicked();
    open(fleetEntry(id, name));
  };
  const leave = (
    <MenuItem className="context-menu-separated" run={backToGalaxy}>
      {t("overlays.menu.back_to_galaxy")}
    </MenuItem>
  );
  if (picked !== null && editable) {
    const label = t("inspector.crumbs.n_selected", { n: picked.length });
    const entry = { ref: { kind: "bodies" as const, system }, label };
    return (
      <MenuFrame {...frame} label={label}>
        <div className="context-menu-header">{label}</div>
        <MenuItem run={() => openFieldFromMap(entry, FLEET_SYSTEM_FIELD)}>
          {t("overlays.menu.move_to_system")}
        </MenuItem>
        <DeleteItem target={{ kind: "fleets", system, ids: picked }} />
        {leave}
      </MenuFrame>
    );
  }
  return (
    <MenuFrame {...frame} label={name}>
      {name !== undefined && <div className="context-menu-header">{name}</div>}
      {inScene && (
        <MenuItem disabled={name === undefined} run={() => show(openFromMap)}>
          {t("overlays.menu.inspect")}
        </MenuItem>
      )}
      {editable && name !== undefined && (
        <>
          <MenuItem run={() => show((entry) => openFieldFromMap(entry, FLEET_SYSTEM_FIELD))}>
            {t("overlays.menu.move_to_system")}
          </MenuItem>
          <DeleteItem target={{ kind: "fleet", system, id, name }} />
        </>
      )}
      {inScene && leave}
    </MenuFrame>
  );
}
