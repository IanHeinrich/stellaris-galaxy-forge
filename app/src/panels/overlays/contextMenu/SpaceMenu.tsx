import { newSystemRows } from "../../../lib/initializer/initializerBrowser";
import { feZoneRefusalAt } from "../../../lib/scenario/feZone";
import { ALL_CLANS_PLACED, nextFreeClan } from "../../../lib/scenario/marauder";
import { useSystemNames } from "../../../store/browserRows";
import { nearestSystem } from "../../../store/editor/editorEdits";
import { addFeZoneAt, NEEDS_A_SYSTEM } from "../../../store/editor/feZoneEdits";
import { useCanEdit } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import {
  lastUsed,
  spawnWeightFor,
  useInitializerBrowserStore,
} from "../../../store/pickers/initializerBrowserStore";
import { useMapChromeStore, type ContextTarget } from "../../../store/mapChromeStore";
import { addMarauderClanAt } from "../../../store/editor/marauderEdits";
import { addNebulaAt } from "../../../store/editor/nebulaEdits";
import { useSpecialPickerStore } from "../../../store/pickers/specialPickerStore";
import { addSystemAt } from "../../../store/editor/systemAddEdits";
import { createSystemFrom, INITIALIZERS_NEED_GAME_DATA } from "../../initializerEntry";
import { focusNebulaRadius } from "../../nebula";
import { AddSystemItems } from "./AddSystemItems";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";
import { NO_SYSTEMS, useZones } from "./menuState";

/** The menu on empty space: what can be placed at the point right-clicked. */
export function SpaceMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "space" }>;
  frame: Frame;
}) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const systemName = useGalaxyStore((s) => s.systemName);
  const canCreate = useCanEdit("create_systems");
  const canNebulae = useCanEdit("nebulae");
  const canAdd = useCanEdit("added_systems");
  const zones = useZones();
  const anchor = nearestSystem(target, systems.values());
  const [anchorName] = useSystemNames(anchor ? [anchor.id] : NO_SYSTEMS);
  const gameData = useGameDataStore((s) => s.status === "ready");
  const defaultKey = useInitializerBrowserStore((s) => s.defaultKey);
  const menu = useMapChromeStore((s) => s.contextMenu);
  const openSpecial = useSpecialPickerStore((s) => s.openAt);
  useInitializerBrowserStore((s) => s.recent);

  if (!canCreate && !canNebulae && !canAdd) return null;
  const zoneRefusal =
    anchor === null
      ? t(NEEDS_A_SYSTEM)
      : feZoneRefusalAt(anchor, target, systems, (s) => systemName(s.id));
  const freeClan = canCreate ? nextFreeClan(systems) : null;
  return (
    <MenuFrame {...frame} label={t("overlays.menu.empty_space")}>
      {canAdd && <AddSystemItems x={target.x} y={target.y} />}
      {canCreate &&
        newSystemRows(defaultKey, lastUsed()).map((row) => (
          <MenuItem
            key={row.label}
            className="menu-item"
            run={() => addSystemAt(target.x, target.y, row.key, spawnWeightFor(row.key))}
          >
            {row.label}
            <span className="count">{row.detail}</span>
          </MenuItem>
        ))}
      {canCreate && (
        <MenuItem
          className="menu-item"
          disabled={!gameData}
          title={gameData ? undefined : t(INITIALIZERS_NEED_GAME_DATA)}
          run={() => createSystemFrom(target.x, target.y)}
        >
          {t("overlays.menu.new_system_from")}
        </MenuItem>
      )}
      {canCreate && menu && (
        <MenuItem
          className="menu-item"
          disabled={!gameData}
          title={gameData ? undefined : t(INITIALIZERS_NEED_GAME_DATA)}
          run={() =>
            openSpecial({ x: target.x, y: target.y }, { x: menu.x, y: menu.y }, menu.perUnit)
          }
        >
          {t("overlays.menu.new_special_system")}
        </MenuItem>
      )}
      {canNebulae && (
        <MenuItem
          className={canCreate || canAdd ? "menu-item context-menu-separated" : "menu-item"}
          run={async () => {
            if (await addNebulaAt(target.x, target.y)) focusNebulaRadius();
          }}
        >
          {t("overlays.menu.new_nebula")}
        </MenuItem>
      )}
      {zones && (
        <MenuItem
          className="menu-item context-menu-separated"
          refusal={zoneRefusal}
          run={() => addFeZoneAt({ x: target.x, y: target.y })}
        >
          {anchorName === undefined
            ? t("overlays.menu.add_fe_zone")
            : t("overlays.menu.add_fe_zone_anchored", { anchor: anchorName })}
        </MenuItem>
      )}
      {canCreate && (
        <MenuItem
          className="menu-item context-menu-separated"
          disabled={freeClan === null}
          title={freeClan === null ? t(ALL_CLANS_PLACED) : undefined}
          run={() => addMarauderClanAt({ x: target.x, y: target.y })}
        >
          {t("overlays.menu.add_marauder_clan")}
        </MenuItem>
      )}
    </MenuFrame>
  );
}
