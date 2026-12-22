import { documentCapabilities } from "../../../lib/capabilities";
import { DELETE_SYSTEM } from "../../../lib/details/systemRemoval";
import { linkToZoneLabel } from "../../../lib/feLinks";
import { addFeZoneRefusal } from "../../../lib/feZone";
import { clanOf, REMOVE_CLAN_HINT } from "../../../lib/marauder";
import { useSystemNames } from "../../../store/browserRows";
import { deletableSystems, useEditorStore } from "../../../store/editorStore";
import { useCanEdit, useFileSessionStore, usePaintLayer } from "../../../store/fileSessionStore";
import {
  linkedTo,
  preventedTo,
  unlinkedTo,
  unpreventedTo,
  useGalaxyStore,
} from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/languageStore";
import { useMapChromeStore, type ContextTarget } from "../../../store/mapChromeStore";
import { canEnterSystem, useSceneStore } from "../../../store/sceneStore";
import { browseInitializers, INITIALIZERS_NEED_GAME_DATA } from "../../initializerEntry";
import { MarauderClanButton } from "../../BulkActions";
import { NEEDS_INITIALIZER, spawnPointsOp, spawnTargets } from "../../spawnPoint";
import { DeleteItem } from "./DeleteItem";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem, RefusableMenuItem } from "./MenuItem";
import { PasteItem } from "./PlanetMoveItems";
import { SelectionItems } from "./SelectionItems";
import { useSelected, useZoneLink, useZones } from "./menuState";

/**
 * The menu on a system: the cut or copied planets pasted there, its lanes to the selection, its
 * scenario roles and its removal.
 */
export function SystemMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "system" }>;
  frame: Frame;
}) {
  const t = useT();
  const closeContextMenu = useMapChromeStore((s) => s.closeContextMenu);
  const applySymmetric = useEditorStore((s) => s.applySymmetric);
  const connectSelectedTo = useEditorStore((s) => s.connectSelectedTo);
  const swapSystems = useEditorStore((s) => s.swapSystems);
  const cutLanesToSelected = useEditorStore((s) => s.cutLanesToSelected);
  const preventLanesToSelected = useEditorStore((s) => s.preventLanesToSelected);
  const allowLanesToSelected = useEditorStore((s) => s.allowLanesToSelected);
  const removeMarauderClan = useEditorStore((s) => s.removeMarauderClan);
  const removeSystems = useEditorStore((s) => s.removeSystems);
  const addFeZone = useEditorStore((s) => s.addFeZone);
  const systems = useGalaxyStore((s) => s.systems);
  const paint = usePaintLayer();
  const capabilities = useFileSessionStore(documentCapabilities);
  const canCreate = useCanEdit("create_systems");
  const zones = useZones();
  const { selection, selected, selectedName } = useSelected();
  const linkItem = useZoneLink();
  const [name] = useSystemNames([target.id]);
  const gameData = useGameDataStore((s) => s.status === "ready");
  const enterable = useFileSessionStore(canEnterSystem);
  const enterSystem = useSceneStore((s) => s.enterSystem);

  const system = systems.get(target.id);
  const inSelection = selection.includes(target.id);
  const inBulk = inSelection && selection.length > 1;
  const canIsolate = (system?.lanes.length ?? 0) > 0;
  const connectable = unlinkedTo(systems, target.id, selection).length;
  const cuttable = linkedTo(systems, target.id, selection).length;
  const preventable = unpreventedTo(systems, target.id, selection).length;
  const allowable = preventedTo(systems, target.id, selection).length;
  const initializerTargets = inBulk ? selection : [target.id];
  // Only a system with an initializer can carry a weight, so a mixed selection weighs the rest.
  const weighable = spawnTargets(initializerTargets, systems, paint);
  const weighted =
    weighable.length > 0 &&
    weighable.every((s) => s.spawn_weight !== null || s.spawn_script !== null);
  const zoneRefusal = system === undefined ? null : addFeZoneRefusal(system, systems);
  const role = system?.marauder ?? null;
  const clanMembers = inSelection ? selection : selection.length === 0 ? [target.id] : null;
  const clanInBulk = inSelection && selection.length === 3;
  const clanItem = canCreate && role === null && !clanInBulk ? clanMembers : null;
  const link = linkItem(selected, system);
  const deletable = deletableSystems([target.id], capabilities, systems)?.kind ?? null;
  return (
    <MenuFrame {...frame} label={name}>
      <div className="context-menu-header">{name}</div>
      <PasteItem system={target.id} className="context-menu-lead" />
      {enterable && (
        <MenuItem run={() => enterSystem(target.id)}>
          {t("overlays.menu.open_system_view")}
        </MenuItem>
      )}
      {inBulk ? (
        <SelectionItems dismiss={closeContextMenu} />
      ) : (
        <>
          <MenuItem
            disabled={!canIsolate}
            sends="IsolateSystem"
            run={() => applySymmetric({ type: "IsolateSystem", system: target.id })}
          >
            {t("overlays.menu.isolate")}
          </MenuItem>
          {selection.length > 0 && !inSelection && (
            <>
              <MenuItem
                disabled={connectable === 0}
                sends="AddLanes"
                run={() => connectSelectedTo(target.id)}
              >
                {t("overlays.menu.connect_selected", { name, count: String(connectable) })}
              </MenuItem>
              {selected !== undefined && (
                <MenuItem sends="SwapSystems" run={() => swapSystems(target.id, selected.id)}>
                  {t("overlays.menu.swap_with", { name: selectedName })}
                </MenuItem>
              )}
              <MenuItem
                disabled={cuttable === 0}
                sends="RemoveLanes"
                run={() => cutLanesToSelected(target.id)}
              >
                {t("overlays.menu.cut_to_selected", { count: String(cuttable) })}
              </MenuItem>
              {canCreate && (
                <>
                  <MenuItem
                    disabled={preventable === 0}
                    sends="PreventLane"
                    run={() => preventLanesToSelected(target.id)}
                  >
                    {t("overlays.menu.prevent_to_selected", { count: String(preventable) })}
                  </MenuItem>
                  <MenuItem
                    disabled={allowable === 0}
                    sends="AllowLane"
                    run={() => allowLanesToSelected(target.id)}
                  >
                    {t("overlays.menu.allow_to_selected", { count: String(allowable) })}
                  </MenuItem>
                </>
              )}
            </>
          )}
        </>
      )}
      {canCreate && (
        <MenuItem
          disabled={!gameData}
          title={gameData ? undefined : t(INITIALIZERS_NEED_GAME_DATA)}
          sends="SetInitializer"
          run={() => browseInitializers(initializerTargets)}
        >
          {initializerTargets.length > 1
            ? t("overlays.menu.set_initializer_many", { n: initializerTargets.length })
            : t("overlays.menu.set_initializer")}
        </MenuItem>
      )}
      {canCreate && (
        <MenuItem
          disabled={weighable.length === 0}
          title={weighable.length === 0 ? t(NEEDS_INITIALIZER) : undefined}
          sends={paint ? "SetSpawnScript" : "SetSpawnWeight"}
          run={() => {
            const op = spawnPointsOp(initializerTargets, systems, !weighted, paint);
            if (op !== null) void applySymmetric(op);
          }}
        >
          {t(
            weighted
              ? weighable.length > 1
                ? "overlays.menu.remove_spawn_many"
                : "overlays.menu.remove_spawn"
              : weighable.length > 1
                ? "overlays.menu.set_spawn_many"
                : "overlays.menu.set_spawn",
            { n: weighable.length },
          )}
        </MenuItem>
      )}
      {zones && (
        <RefusableMenuItem refusal={zoneRefusal} sends="SetFeZone" run={() => addFeZone(target.id)}>
          {t("overlays.menu.add_fe_zone")}
        </RefusableMenuItem>
      )}
      {link !== null && (
        <MenuItem sends="SetFeLinks" run={link.run}>
          {linkToZoneLabel(link.change, selectedName)}
        </MenuItem>
      )}
      {clanItem !== null && (
        <MarauderClanButton ids={clanItem} dismiss={closeContextMenu} itemRole="menuitem" />
      )}
      {canCreate && role !== null && (
        <MenuItem
          className="hinted"
          title={t(REMOVE_CLAN_HINT)}
          sends="SetInitializer"
          run={() => removeMarauderClan(clanOf(role))}
        >
          {t("overlays.menu.remove_marauder_clan", { clan: String(clanOf(role)) })}
          <span className="muted">{t(REMOVE_CLAN_HINT)}</span>
        </MenuItem>
      )}
      {deletable === "held" && !inBulk && (
        <DeleteItem
          className="context-menu-separated"
          target={{ kind: "system", system: target.id, id: target.id, name }}
        />
      )}
      {(deletable === "systems" || deletable === "added") && (
        <MenuItem
          className="context-menu-separated"
          sends="RemoveSystem"
          run={() => removeSystems([target.id])}
        >
          {t(DELETE_SYSTEM)}
        </MenuItem>
      )}
    </MenuFrame>
  );
}
