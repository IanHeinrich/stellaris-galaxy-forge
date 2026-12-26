import type { MegastructureSummary } from "../../../generated/MegastructureSummary";
import { documentCapabilities, supports } from "../../../lib/capabilities";
import { megastructureName } from "../../../lib/megastructures/megastructureLabels";
import { planetPageOffers } from "../../../lib/details/planetOffers";
import { ADD_MEGASTRUCTURE_HERE_LABEL } from "../../../lib/megastructures/megastructureCopy";
import { snapBody, snapLabel } from "../../../lib/megastructures/megastructureMoves";
import { megastructurePageNeeds, originOf } from "../../../lib/megastructures/placedRows";
import { backToGalaxy } from "../../../store/commands";
import { useT } from "../../../store/app/languageStore";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { megastructureEntry, useInspectorStore } from "../../../store/inspectorStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import { useSceneStore } from "../../../store/sceneStore";
import { applyGeometry, useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useSystemBodyNames } from "../../useBodyName";
import { AddMegastructureItem, BodyMegastructureItem } from "./AddMegastructureItem";
import { DeleteItem } from "./DeleteItem";
import { MenuFrame, type Frame } from "./MenuFrame";
import { MenuItem } from "./MenuItem";

/**
 * The menu on a megastructure in the system view: its page where the document has one, a
 * floating one's way back to its planet's point, another megastructure where it stands, its
 * deletion or its ring world's, and the way out.
 */
export function MegastructureMenu({
  target,
  frame,
}: {
  target: Extract<ContextTarget, { kind: "megastructure" }>;
  frame: Frame;
}) {
  const t = useT();
  const openFromMap = useInspectorStore((s) => s.openFromMap);
  const row = useDetailsStore((s) =>
    s.details.get(target.system)?.megastructures.find((m) => m.id === target.id),
  );
  const names = useGameDataStore((s) => s.names);
  const removable = useFileSessionStore((s) => documentCapabilities(s).remove_megastructures);
  const needs = megastructurePageNeeds(row === undefined ? undefined : originOf(row));
  const paged = useFileSessionStore(
    (s) => needs !== null && supports(documentCapabilities(s), needs),
  );
  const name = row === undefined ? undefined : megastructureName(row.kind, names);
  const inspect = () => {
    if (name === undefined) return;
    useSceneStore.getState().clearBodies();
    openFromMap(megastructureEntry(target.id, name));
  };
  return (
    <MenuFrame {...frame} label={name}>
      {name !== undefined && <div className="context-menu-header">{name}</div>}
      {paged && (
        <MenuItem disabled={name === undefined} run={inspect}>
          {t("overlays.menu.inspect")}
        </MenuItem>
      )}
      {row !== undefined && <SnapItem system={target.system} row={row} />}
      {row !== undefined && <AddBesideItem system={target.system} row={row} />}
      {removable && name !== undefined && row !== undefined && (
        <DeleteItem
          target={{
            kind: "megastructure",
            system: target.system,
            id: target.id,
            name,
            row: row.kind,
          }}
        />
      )}
      <MenuItem className="context-menu-separated" run={backToGalaxy}>
        {t("overlays.menu.back_to_galaxy")}
      </MenuItem>
    </MenuFrame>
  );
}

/** Stands a floating megastructure back at its planet's point, where it stands away from it. */
function SnapItem({ system, row }: { system: number; row: MegastructureSummary }) {
  useT();
  const { editing, layout } = useSystemGeometry(system);
  const type = useGameDataStore((s) => s.megastructureTypes.get(row.kind));
  const named = useSystemBodyNames(system);
  const body = editing.megastructures ? snapBody(row, type, layout.bodies) : null;
  if (body === null) return null;
  const at = { place: "body", body } as const;
  const run = () => {
    void applyGeometry({ kind: "moveMegastructure", system, megastructure: row.id, at });
  };
  return <MenuItem run={run}>{snapLabel(named(body)?.text ?? `#${body}`)}</MenuItem>;
}

/**
 * Opens the Add megastructure dialog where `row` stands, so a body a megastructure covers can
 * take another: on its body, or at its point for one in empty space.
 */
function AddBesideItem({ system, row }: { system: number; row: MegastructureSummary }) {
  const t = useT();
  const offered = useFileSessionStore(
    (s) => planetPageOffers(documentCapabilities(s)).addMegastructure,
  );
  if (row.planet !== null) return <BodyMegastructureItem system={system} body={row.planet} />;
  if (!offered || row.at === null) return null;
  const [x, y] = row.at;
  return (
    <AddMegastructureItem
      system={system}
      spot={{ kind: "space", x, y }}
      label={t(ADD_MEGASTRUCTURE_HERE_LABEL)}
    />
  );
}
