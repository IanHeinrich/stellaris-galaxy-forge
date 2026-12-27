import { ADD_MOON_LABEL, takesMoons } from "../../../lib/addBody";
import { lockedToName } from "../../../lib/details/orbitIntent";
import { nextMoonRing, orbitParent } from "../../../lib/details/orbitReach";
import { planetPageOffers } from "../../../lib/details/planetOffers";
import { isRingSegment } from "../../../lib/megastructures/ringWorldRemoval";
import { documentCapabilities } from "../../../lib/capabilities";
import { isStar } from "../../../lib/details/starBody";
import { addBodyAt } from "../../../store/bodies/bodyEdits";
import { backToGalaxy } from "../../../store/commands";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { bodyEntry, useInspectorStore } from "../../../store/inspectorStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { useSceneStore } from "../../../store/sceneStore";
import { useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useAddBodyStore } from "../../../store/pickers/addBodyStore";
import { useSystemBodyNames } from "../../useBodyName";
import { AddBodyItems } from "./AddBodyItems";
import { BodyMegastructureItem } from "./AddMegastructureItem";
import { DeleteItem } from "./DeleteItem";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";
import { CopyItem, CutItem } from "./PlanetMoveItems";

/**
 * The menu on a body in the system view: its page, the selection's cut and copy unless it is a
 * ring world segment, its lock, a new moon or megastructure on it, its deletion or its ring
 * world's, and the way back out.
 */
export function BodyMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "body" }>;
  frame: Frame;
}) {
  const t = useT();
  const openFromMap = useInspectorStore((s) => s.openFromMap);
  const details = useDetailsStore((s) => s.details.get(target.system));
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const { layout, editing, frame: geometry } = useSystemGeometry(target.system);
  const locked = useSceneStore((s) => s.lockedBodies.has(target.id));
  const lockBody = useSceneStore((s) => s.lockBody);
  const unlockBody = useSceneStore((s) => s.unlockBody);
  const named = useSystemBodyNames(target.system);
  const nameOf = (id: number) => named(id)?.text;
  const listed = named(target.id);
  const name = listed?.text;
  const placed = layout.bodies.find((b) => b.id === target.id);
  const lockable = placed !== undefined && editing.bodies.get(target.id)?.move === true;
  const planet = details?.planets.find((p) => p.id === target.id);
  const moon = planet?.moon === true;
  const capabilities = useFileSessionStore((s) => documentCapabilities(s));
  const star = planet !== undefined && isStar(planet, { planetClasses, starClasses });
  const segment = planet !== undefined && isRingSegment(planet.class);
  const offers = planetPageOffers(capabilities, {
    star,
    ringable: false,
    moonHost:
      planet !== undefined &&
      takesMoons(
        planet,
        details?.planets.find((p) => p.id === planet.parent),
        {
          star,
          asteroid: planetClasses.get(planet.class)?.asteroid === true,
        },
      ),
  });
  const addMoon = (planetClass: string | null) =>
    addBodyAt(
      target.system,
      { radius: nextMoonRing(geometry, target.id), angle: 0 },
      target.id,
      planetClass,
    );
  const lockTo = placed === undefined ? null : lockedToName(orbitParent(layout, placed), nameOf);
  return (
    <MenuFrame {...frame} label={name}>
      {name !== undefined && <div className="context-menu-header">{name}</div>}
      <MenuItem
        disabled={name === undefined}
        run={() => {
          if (listed !== undefined) openFromMap(bodyEntry(target.system, target.id, listed.text));
        }}
      >
        {t("overlays.menu.inspect")}
      </MenuItem>
      {!segment && <CutItem system={target.system} />}
      {!star && !segment && <CopyItem system={target.system} />}
      {lockable &&
        (locked ? (
          <MenuItem run={() => unlockBody(target.id)}>{t("overlays.menu.unlock")}</MenuItem>
        ) : (
          <MenuItem run={() => lockBody(target.id)}>
            {lockTo === null
              ? t("overlays.menu.lock_to_star")
              : t("overlays.menu.lock_to", { name: lockTo })}
          </MenuItem>
        ))}
      {offers.addMoon && (
        <AddBodyItems
          label={t(ADD_MOON_LABEL)}
          moon
          add={addMoon}
          choose={() => useAddBodyStore.getState().openAt(target.system, { around: target.id })}
        />
      )}
      <BodyMegastructureItem system={target.system} body={target.id} />
      {offers.deleteBody && name !== undefined && planet !== undefined && (
        <DeleteItem
          target={{
            kind: "planet",
            system: target.system,
            id: target.id,
            name,
            body: star ? "star" : moon ? "moon" : "planet",
            class: planet.class,
          }}
        />
      )}
      <MenuItem className="context-menu-separated" run={backToGalaxy}>
        {t("overlays.menu.back_to_galaxy")}
      </MenuItem>
    </MenuFrame>
  );
}
