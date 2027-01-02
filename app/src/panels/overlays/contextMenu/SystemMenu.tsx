import { documentCapabilities } from "../../../lib/capabilities";
import { DELETE_SYSTEM } from "../../../lib/details/systemRemoval";
import { linkToZoneLabel } from "../../../lib/scenario/feLinks";
import { addFeZoneRefusal } from "../../../lib/scenario/feZone";
import { clanOf, REMOVE_CLAN_HINT } from "../../../lib/scenario/marauder";
import { useSystemNames } from "../../../store/browserRows";
import { applySymmetric } from "../../../store/editor/editorEdits";
import { addFeZone } from "../../../store/editor/feZoneEdits";
import { useCanEdit, useFileSessionStore, usePaintLayer } from "../../../store/fileSessionStore";
import {
  linkedTo,
  preventedTo,
  unlinkedTo,
  unpreventedTo,
  useGalaxyStore,
} from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import {
  allowLanesToSelected,
  connectSelectedTo,
  cutLanesToSelected,
  preventLanesToSelected,
} from "../../../store/editor/laneEdits";
import { useT } from "../../../store/app/languageStore";
import { useMapChromeStore, type ContextTarget } from "../../../store/mapChromeStore";
import { removeMarauderClan } from "../../../store/editor/marauderEdits";
import { swapSystems } from "../../../store/editor/positionEdits";
import { deletableSystems, removeSystems } from "../../../store/editor/removalEdits";
import { useSaveSystemStore } from "../../../store/pickers/saveSystemStore";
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
 * scenario roles, saving it to My systems and its removal.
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
  const openSaveSystem = useSaveSystemStore((s) => s.openFor);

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
            run={() => applySymmetric({ type: "IsolateSystem", system: target.id })}
          >
            {t("overlays.menu.isolate")}
          </MenuItem>
          {selection.length > 0 && !inSelection && (
            <>
              <MenuItem disabled={connectable === 0} run={() => connectSelectedTo(target.id)}>
                {t("overlays.menu.connect_selected", { name, count: String(connectable) })}
              </MenuItem>
              {selected !== undefined && (
                <MenuItem run={() => swapSystems(target.id, selected.id)}>
                  {t("overlays.menu.swap_with", { name: selectedName })}
                </MenuItem>
              )}
              <MenuItem disabled={cuttable === 0} run={() => cutLanesToSelected(target.id)}>
                {t("overlays.menu.cut_to_selected", { count: String(cuttable) })}
              </MenuItem>
              {canCreate && (
                <>
                  <MenuItem
                    disabled={preventable === 0}
                    run={() => preventLanesToSelected(target.id)}
                  >
                    {t("overlays.menu.prevent_to_selected", { count: String(preventable) })}
                  </MenuItem>
                  <MenuItem disabled={allowable === 0} run={() => allowLanesToSelected(target.id)}>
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
        <RefusableMenuItem refusal={zoneRefusal} run={() => addFeZone(target.id)}>
          {t("overlays.menu.add_fe_zone")}
        </RefusableMenuItem>
      )}
      {link !== null && (
        <MenuItem run={link.run}>{linkToZoneLabel(link.change, selectedName)}</MenuItem>
      )}
      {clanItem !== null && (
        <MarauderClanButton ids={clanItem} dismiss={closeContextMenu} itemRole="menuitem" />
      )}
      {canCreate && role !== null && (
        <MenuItem
          className="hinted"
          title={t(REMOVE_CLAN_HINT)}
          run={() => removeMarauderClan(clanOf(role))}
        >
          {t("overlays.menu.remove_marauder_clan", { clan: String(clanOf(role)) })}
          <span className="muted">{t(REMOVE_CLAN_HINT)}</span>
        </MenuItem>
      )}
      {capabilities.added_systems && !inBulk && (
        <MenuItem className="context-menu-separated" run={() => openSaveSystem(target.id)}>
          {t("overlays.menu.save_system")}
        </MenuItem>
      )}
      {deletable === "held" && !inBulk && (
        <DeleteItem
          className="context-menu-separated"
          target={{ kind: "system", system: target.id, id: target.id, name }}
        />
      )}
      {(deletable === "systems" || deletable === "added") && (
        <MenuItem className="context-menu-separated" run={() => removeSystems([target.id])}>
          {t(DELETE_SYSTEM)}
        </MenuItem>
      )}
    </MenuFrame>
  );
}
