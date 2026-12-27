import { useMemo } from "react";
import type { ClusterRoll } from "../../generated/ClusterRoll";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { Span } from "../../generated/Span";
import { pickCard, type CardLine, type LayoutAdd } from "../../lib/addSystem";
import { entryKey, entryName, type AddEntry } from "../../lib/addSystemRows";
import { isAsteroidClass } from "../../lib/details/spawnFacts";
import { crisisVariantKeys } from "../../lib/details/starClass";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import { gameStarSets, randomStarsCard } from "../../lib/multiStar";
import { placesOf } from "../../lib/placedSystems";
import { nodeName } from "../../lib/names";
import { valueOf } from "../../lib/read";
import { type SpecialEntry } from "../../lib/specialPicks";
import { listed } from "../../lib/text";
import { sampleGalaxy } from "../../map/still/SampleGalaxy";
import { StillCanvas } from "../../map/still/StillCanvas";
import { surroundings } from "../../map/still/surroundings";
import { systemPicture } from "../../map/system/picture/SystemPicture";
import { useT } from "../../store/app/languageStore";
import { useSpecialLinks } from "../../store/galaxy/specialLinks";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { useGameDataStore } from "../../store/gameDataStore";
import { shownNow, useAddSystemStore } from "../../store/pickers/addSystemStore";
import { ReadLine } from "../ReadLine";
import { BrowseFact, PickNotes, PickWarnings } from "../specialPicker/PickNotes";
import { SavedFacts } from "../savedSystems/SavedFacts";
import { SymmetryNote } from "../SymmetryNote";
import { planetsText, specialFacts, useRandomPlanets } from "./rowFacts";
import { usePlanetNames } from "./usePlanetNames";

/** The small map's size, in pixels. */
const MAP = { width: 150, height: 140 };
const NO_SYSTEMS: readonly PlacedSystem[] = [];

/** The planets of `systems`, none of their stars, moons or asteroids; null before they are known. */
function usePlanets(systems: readonly PlacedSystem[] | null): readonly PlanetSummary[] | null {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  return useMemo(
    () =>
      systems?.flatMap((system) =>
        system.details.planets.filter(
          (body) => body.role === "planet" && !isAsteroidClass(body.class, planetClasses),
        ),
      ) ?? null,
    [systems, planetClasses],
  );
}

/** "6, from a possible 3 to 8" once a system is rolled, else how many it can have. */
function rolledPlanets(span: Span, rolled: number | null): string {
  if (rolled === null || span.min === span.max) return planetsText(span);
  return t("fields.add_system.planets_rolled", {
    count: rolled,
    min: String(span.min),
    max: String(span.max),
  });
}

function Facts({ lines }: { lines: readonly CardLine[] }) {
  return lines.map((line) => (
    <BrowseFact key={line.label} label={line.label}>
      {line.text}
    </BrowseFact>
  ));
}

/** What a rolled system of one star holds, and how many the galaxy has. */
function StarFacts({
  entry,
  planets,
}: {
  entry: Extract<AddEntry, { kind: "star" }>;
  planets: number | null;
}) {
  const t = useT();
  const picks = useGeneratorStore((s) => s.picks);
  const refreshPicks = useGeneratorStore((s) => s.refreshPicks);
  const { summary } = entry;
  if (summary === undefined) return <ReadLine read={picks} waiting="" onRetry={refreshPicks} />;
  return (
    <div className="browse-facts">
      <BrowseFact label={t("edits.pick_card.planets")}>
        {rolledPlanets(summary.planets, planets)}
      </BrowseFact>
      {summary.in_galaxy !== null && (
        <BrowseFact label={t("fields.add_system.in_this_galaxy")}>
          {t("counts.system", { n: summary.in_galaxy })}
        </BrowseFact>
      )}
    </div>
  );
}

/** Which stars a random system of several draws from, how they stand, and its planets. */
function RandomStarsFacts({
  entry,
  planets,
}: {
  entry: Extract<AddEntry, { kind: "stars" }>;
  planets: number | null;
}) {
  const t = useT();
  const views = useGameDataStore((s) => s.starClasses);
  const arrangements = valueOf(useGameDataStore((s) => s.arrangements)) ?? [];
  const span = useRandomPlanets(entry);
  const sets = gameStarSets(views.values(), entry.count, crisisVariantKeys(views.values())).length;
  const planetsLabel = t("edits.pick_card.planets");
  const lines = randomStarsCard(entry.count, arrangements, sets).map((line) =>
    line.label === planetsLabel && span !== null
      ? { ...line, text: rolledPlanets(span, planets) }
      : line,
  );
  return (
    <div className="browse-facts">
      <Facts lines={lines} />
    </div>
  );
}

/** Why a cluster's systems can't go where they were rolled, each by name. */
function ClusterRefusals({ roll }: { roll: ClusterRoll }) {
  const t = useT();
  const refused = roll.members.flatMap(({ name, refused: reason }) =>
    reason === null ? [] : [{ name, reason }],
  );
  return (
    <>
      {refused.map((member, i) => (
        <div key={i} className="pick-note warn">
          {t("fields.special_picker.refused", member)}
        </div>
      ))}
      {refused.length > 0 && (
        <div className="pick-note muted">{t("fields.special_picker.shuffle_or_move")}</div>
      )}
    </>
  );
}

/** What a special system holds, comes with and comes without, and how the galaxy stands with it. */
function SpecialFacts({
  entry,
  system,
  planets,
  how,
}: {
  entry: SpecialEntry;
  system: PlacedSystem | undefined;
  planets: readonly PlanetSummary[] | null;
  how: LayoutAdd["kind"];
}) {
  const t = useT();
  const extras = useAddSystemStore((s) => s.extras);
  const roll = useAddSystemStore((s) => s.roll);
  const { summary } = entry.pick;
  const cluster = entry.kind === "cluster" ? entry.pick.cluster : null;
  const keeper = useGalaxyStore((s) => s.systems.get(summary.story_kept?.system ?? -1));
  // What the game rolls is known only where it can't vary.
  const { min, max } = summary.planets;
  const known = how === "built" || min === max ? planets : null;
  const named = usePlanetNames(system, cluster ? null : known);
  const card = pickCard(
    summary,
    cluster ? { storyKept: cluster.story_kept } : entryName(entry),
    how === "built" ? { kind: "built", extras } : { kind: "script" },
    { planets: named, storyAt: keeper && nodeName(keeper.name), layout: true },
  );
  // The star of one system stands under its name, and its planets by name once it is rolled.
  const said = new Set([t("edits.pick_card.star"), t("edits.pick_card.planets")]);
  return (
    <>
      {roll !== null && <ClusterRefusals roll={roll} />}
      <PickWarnings card={card} />
      <div className="browse-facts">
        <BrowseFact label={t("edits.pick_card.planets")}>
          {named.length > 0
            ? listed(named, "comma")
            : rolledPlanets(summary.planets, known?.length ?? null)}
        </BrowseFact>
        <Facts lines={card.lines.filter((line) => !said.has(line.label))} />
        {roll !== null && how === "built" && (
          <BrowseFact label={t("fields.special_picker.systems")}>
            {listed(
              roll.members.map((m) => m.name),
              "comma",
            )}
          </BrowseFact>
        )}
      </div>
      <PickNotes card={card} />
    </>
  );
}

/** Where the systems go on the galaxy map, with the lanes that would join them to the ones near. */
function WhereMap({ at, shown }: { at: Pt; shown: readonly PlacedSystem[] }) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const grid = useGalaxyStore((s) => s.grid);
  const join = useAddSystemStore((s) => s.join);
  const added = useMemo(() => placesOf(shown), [shown]);
  const links = useSpecialLinks(join && shown.length > 0 ? added : null);
  const sample = useMemo(() => {
    const planned = links.flatMap(([index, id]) => {
      const to = systems.get(id);
      return to === undefined ? [] : [{ a: added.places[index], b: to }];
    });
    const nodes = shown.map((system) => system.node);
    return surroundings({ at, added: nodes, systems, grid, planned }, MAP.width, MAP.height);
  }, [at, shown, added, links, systems, grid]);
  return (
    <StillCanvas
      subject={sample}
      mount={sampleGalaxy}
      className="as-map"
      label={t("fields.add_system.map_picture")}
    />
  );
}

/** The highlighted row: its system as it would be placed, what it holds, where it goes and the options. */
export function AddDetail({
  entry,
  at,
  how,
  keys,
  refused,
}: {
  entry: AddEntry | null;
  at: Pt;
  /** The rows listed. */
  keys: readonly string[];
  how: LayoutAdd["kind"];
  /** Why it can't go there, or can't be made; a cluster's systems say why each can't. */
  refused: string | null;
}) {
  const t = useT();
  const shown = useAddSystemStore((s) => s.shown);
  const now = useAddSystemStore(shownNow);
  const extras = useAddSystemStore((s) => s.extras);
  const setExtras = useAddSystemStore((s) => s.setExtras);
  const join = useAddSystemStore((s) => s.join);
  const setJoin = useAddSystemStore((s) => s.setJoin);
  // The last picture stays while the next is made, but what it holds is not the next one's.
  const systems = shown?.systems ?? NO_SYSTEMS;
  const own = entry !== null && now?.key === entryKey(entry) ? now.systems : null;
  const planets = usePlanets(own);
  if (entry === null) {
    return (
      <div className="browse-detail muted">{t("fields.special_picker.nothing_highlighted")}</div>
    );
  }
  const name = entryName(entry);
  const special = entry.kind === "layout" || entry.kind === "cluster" ? entry : null;
  return (
    <div className="browse-detail as-detail">
      <StillCanvas
        subject={systems[0] ?? null}
        mount={systemPicture}
        className="as-picture"
        label={t("fields.add_system.picture", { name })}
      />
      <div className="browse-detail-name">{name}</div>
      <div className="muted">
        {entry.kind === "star" || entry.kind === "stars"
          ? t("fields.add_system.random_planets")
          : specialFacts(entry).filter(Boolean).join(" · ")}
      </div>
      <div className="as-where">
        <WhereMap at={at} shown={systems} />
        <div>
          <label className="check-row">
            <input
              type="checkbox"
              checked={join}
              onChange={(e) => setJoin(e.currentTarget.checked)}
            />
            {t("fields.special_picker.join")}
          </label>
          {how === "built" && (special?.pick.summary.comes_with ?? []).length > 0 && (
            <label className="check-row">
              <input
                type="checkbox"
                checked={extras}
                onChange={(e) => setExtras(e.currentTarget.checked)}
              />
              {t("fields.special_picker.extras")}
            </label>
          )}
        </div>
      </div>
      <div key={entryKey(entry)} className="as-more">
        {refused !== null && <div className="pick-note warn">{refused}</div>}
        <SymmetryNote
          at={at}
          uncopied={special !== null ? "special" : entry.kind === "saved" ? "saved" : undefined}
          className="pick-note muted"
        />
        {entry.kind === "star" && <StarFacts entry={entry} planets={planets?.length ?? null} />}
        {entry.kind === "stars" && (
          <RandomStarsFacts entry={entry} planets={planets?.length ?? null} />
        )}
        {entry.kind === "saved" && (
          <SavedFacts entry={entry} system={own?.[0]} planets={planets} keys={keys} />
        )}
        {special && <SpecialFacts entry={special} system={own?.[0]} planets={planets} how={how} />}
        {special && (
          <div className="muted mono as-key">
            {special.kind === "cluster"
              ? special.pick.cluster.layouts.join(" + ")
              : special.pick.layout.key}
          </div>
        )}
      </div>
    </div>
  );
}
