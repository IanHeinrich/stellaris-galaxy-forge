import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { bodyClassName } from "../../../lib/details/labels";
import { documentCapabilities } from "../../../lib/capabilities";
import { capabilityFor } from "../../../lib/entities";
import { sameIds } from "../../../lib/ids";
import { t } from "../../../lib/i18n";
import type { Names } from "../../../lib/names";
import { copyLabel, cutHint, cutLabel, movingBodies, selectionLine } from "../../../lib/planetMove";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { bodyEntry, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/app/languageStore";
import {
  cutAvailability,
  cutBlocked,
  cutPlanets,
  usePlanetMoveStore,
} from "../../../store/bodies/planetMoveStore";
import { pickedIn, useSceneStore, type BodySelection } from "../../../store/sceneStore";
import { ReadLine } from "../../ReadLine";
import { useSystemBodyNamer } from "../../useBodyName";
import { PageHead } from "../PageHead";
import { Empty, Section } from "../parts";
import { BodySelectionFields } from "./BodySelectionFields";
import { FleetSelectionView } from "./FleetSelectionView";
import { SelectedList } from "./SelectedList";

/** What a selected body is, after its name: a moon's planet, a colony's owner or its class, and its moons. */
function bodyNote(
  body: PlanetSummary,
  planets: readonly PlanetSummary[],
  nameOf: (id: number) => string,
  countryName: (id: number) => string,
  names: Names,
): string {
  const parts: string[] = [];
  if (body.moon && body.parent !== null)
    parts.push(t("selection.bodies.moon_of", { name: nameOf(body.parent) }));
  else if (body.colonised && body.owner !== null) {
    parts.push(t("selection.bodies.colony_of", { owner: countryName(body.owner) }));
  } else parts.push(bodyClassName(body.class, names));
  const moons = planets.filter((p) => p.parent === body.id).length;
  if (moons > 0) parts.push(t("counts.moon", { n: moons }));
  return parts.join(" · ");
}

/**
 * Two or more bodies, or fleets, selected in a system's view. Of bodies: what moves with them, each body with a × that
 * drops it from the selection, Cut, or Cancel move once these planets are cut, and, where the
 * document takes it, the planet page's fields for all of them at once.
 */
export function BodySelectionView({ entry }: { entry: Entry }) {
  const system = entry.ref.kind === "bodies" ? entry.ref.system : null;
  const selection = useSceneStore(pickedIn);
  const ofFleets = useSceneStore((s) => s.fleetSelection !== null);
  const t = useT();
  if (system === null || selection === null || selection.system !== system) {
    return <Empty>{t("selection.bodies.none")}</Empty>;
  }
  return ofFleets ? (
    <FleetSelectionView selection={selection} />
  ) : (
    <SelectedBodies selection={selection} />
  );
}

/** The summary of `selection`, two or more bodies of one system. */
function SelectedBodies({ selection }: { selection: BodySelection }) {
  const { system } = selection;
  const t = useT();
  const toggleBody = useSceneStore((s) => s.toggleBody);
  const selectionTargets = usePlanetMoveStore((s) => s.selectionTargets);
  const cut = usePlanetMoveStore((s) => s.cut);
  const cutSelection = usePlanetMoveStore((s) => s.cutSelection);
  const followSelection = usePlanetMoveStore((s) => s.followSelection);
  const cancelCut = usePlanetMoveStore((s) => s.cancelCut);
  const copySelection = usePlanetMoveStore((s) => s.copySelection);
  const copies = useFileSessionStore((s) => documentCapabilities(s).add_bodies);
  const read = useDetailsStore((s) => s.details.get(system));
  const names = useGameDataStore((s) => s.names);
  const countryName = useGalaxyStore((s) => s.countryName);
  const nameIn = useSystemBodyNamer(system);

  const planets = read?.planets ?? [];
  const bodyOf = (id: number) => planets.find((p) => p.id === id);
  const nameOf = (id: number) => nameIn(id) ?? `#${id}`;
  const moving = movingBodies(selection.ids, (id) => bodyOf(id)?.parent ?? null);
  const movingSet = new Set(moving);
  const moonsAlong = planets.filter((p) => p.parent !== null && movingSet.has(p.parent)).length;
  const leaving = moving.flatMap((id) => {
    const body = bodyOf(id);
    return body?.moon && body.parent !== null
      ? [{ moon: nameOf(id), planet: nameOf(body.parent) }]
      : [];
  });

  const availability = cutAvailability(selection, selectionTargets);
  const taken = cutPlanets(selection, selectionTargets, read);
  const isCut = cut !== null && cut.from === system && sameIds(cut.planets, taken);
  const kind = useFileSessionStore((s) => s.kind);
  const editsBodies = useFileSessionStore((s) => documentCapabilities(s).edit_bodies);

  return (
    <>
      <PageHead name={t("counts.planet", { n: moving.length })} />
      <div className="ins-line muted">
        <span>{selectionLine(moving.length, moonsAlong, leaving)}</span>
      </div>
      <SelectedList
        id="bodies.planets"
        title={t("selection.bodies.planets")}
        ids={selection.ids}
        requires={capabilityFor("planet")}
        openTitle={t("selection.bodies.open_planet")}
        nameOf={nameOf}
        noteOf={(id) => {
          const body = bodyOf(id);
          return body === undefined ? null : bodyNote(body, planets, nameOf, countryName, names);
        }}
        entryOf={(id, name) => bodyEntry(system, id, name)}
        onDrop={(id) => toggleBody(system, id)}
      />
      <Section id="bodies.actions" title={t("selection.bodies.actions")}>
        <div className="ins-bulk">
          {isCut ? (
            <button type="button" onClick={() => cancelCut()}>
              {t("selection.bodies.cancel_move")}
            </button>
          ) : (
            <button
              type="button"
              disabled={availability.kind !== "ready"}
              title={cutBlocked(availability)}
              onClick={() => cutSelection()}
            >
              {cutLabel(taken.map((id) => ({ name: nameOf(id), moon: bodyOf(id)?.moon === true })))}
            </button>
          )}
          {copies && (
            <button type="button" onClick={() => void copySelection()}>
              {copyLabel(
                moving.map((id) => ({ name: nameOf(id), moon: bodyOf(id)?.moon === true })),
              )}
            </button>
          )}
        </div>
        {!isCut && selectionTargets.kind === "failed" && (
          <ReadLine
            read={selectionTargets}
            waiting=""
            failed={(message) => t("selection.bodies.targets_failed", { message })}
            className="muted ins-hint"
            onRetry={followSelection}
          />
        )}
        <div className="muted ins-hint">{cutHint(isCut)}</div>
      </Section>
      {editsBodies && kind !== null && (
        <BodySelectionFields key={kind} kind={kind} selection={selection} read={read} />
      )}
    </>
  );
}
