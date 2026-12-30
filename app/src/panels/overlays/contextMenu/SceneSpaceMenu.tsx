import { ADD_PLANET_LABEL } from "../../../lib/addBody";
import { documentCapabilities } from "../../../lib/capabilities";
import { defaultBeltKind } from "../../../lib/details/orbitIntent";
import { planetPageOffers } from "../../../lib/details/planetOffers";
import { ADD_MEGASTRUCTURE_HERE_LABEL } from "../../../lib/megastructures/megastructureCopy";
import { placementAt } from "../../../lib/planetMove";
import { addBodyAt } from "../../../store/bodies/bodyEdits";
import { useSystemNames } from "../../../store/browserRows";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { backToGalaxy } from "../../../store/commands";
import { useT } from "../../../store/app/languageStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { applyGeometry, useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useAddBodyStore } from "../../../store/pickers/addBodyStore";
import { AddAmbientObjectItem } from "./AddAmbientObjectItem";
import { AddBodyItems } from "./AddBodyItems";
import { AddMegastructureItem } from "./AddMegastructureItem";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";
import { PasteItem } from "./PlanetMoveItems";

/**
 * The menu on the empty space of the system view: the cut or copied planets pasted where it was
 * pressed, a new planet, belt, megastructure or ambient object there, and the way out.
 */
export function SceneSpaceMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "systemSpace" }>;
  frame: Frame;
}) {
  const t = useT();
  const [name] = useSystemNames([target.system]);
  const { editing, frame: geometry } = useSystemGeometry(target.system);
  const radius = Math.round(Math.hypot(target.x, target.y));
  const belt = editing.belts && radius > 0;
  const capabilities = useFileSessionStore((s) => documentCapabilities(s));
  const offers = planetPageOffers(capabilities);
  const planet = offers.addPlanet && radius > 0;
  const addBelt = () =>
    applyGeometry({
      kind: "addBelt",
      system: target.system,
      beltKind: defaultBeltKind(geometry.details),
      radius,
    });
  return (
    <MenuFrame {...frame} label={name}>
      <div className="context-menu-header">{name}</div>
      <PasteItem system={target.system} at={placementAt(target.x, target.y)} />
      {planet && (
        <AddBodyItems
          label={t(ADD_PLANET_LABEL)}
          moon={false}
          add={(planetClass) =>
            addBodyAt(target.system, placementAt(target.x, target.y), null, planetClass)
          }
          choose={() =>
            useAddBodyStore
              .getState()
              .openAt(target.system, { at: placementAt(target.x, target.y) })
          }
        />
      )}
      {belt && (
        <MenuItem run={addBelt}>{t("overlays.menu.add_belt", { radius: String(radius) })}</MenuItem>
      )}
      {offers.addMegastructure && (
        <AddMegastructureItem
          system={target.system}
          spot={{ kind: "space", x: target.x, y: target.y }}
          label={t(ADD_MEGASTRUCTURE_HERE_LABEL)}
        />
      )}
      {capabilities.ambient_objects && (
        <AddAmbientObjectItem system={target.system} x={target.x} y={target.y} />
      )}
      <MenuItem
        run={backToGalaxy}
        className={
          belt || planet || offers.addMegastructure || capabilities.ambient_objects
            ? "context-menu-separated"
            : undefined
        }
      >
        {t("overlays.menu.back_to_galaxy")}
      </MenuItem>
    </MenuFrame>
  );
}
