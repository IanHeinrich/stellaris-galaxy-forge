import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { discRadius } from "../../lib/details/discs";
import { PLANET_ICON_KEYS } from "../../lib/details/icons";
import { boundsText, isColony, shownBodyName } from "../../lib/details/labels";
import { bodyMarks, NO_MARKS, type BodyMarks } from "../../lib/details/layout";
import type { BodyPlacement, SystemLayout } from "../../lib/details/orbits";
import { planetResourceRows, type ResourceRow } from "../../lib/details/resources";
import { maySpawn, neverSpawns } from "../../lib/details/spawnFacts";
import { isStarBody, singleStarClasses, STAR_BODY_CLASS } from "../../lib/details/starBody";
import type { Ownership } from "../../lib/empires/ownership";
import { bodyModelKey } from "../../lib/megastructures/structures";
import { clusterOffsets } from "../../lib/visual/starCluster";
import { drawnStarClass } from "../../lib/visual/starGlyphs";
import { bodyLook, type BodyLook } from "./look";
import type { SystemSources } from "./sources";

/**
 * One body the scene draws, resolved from its source: a save and a scenario that say the same
 * about a body give the same scene body, apart from what the scenario leaves to chance. The
 * layers draw from these fields alone.
 */
export interface SceneBody {
  readonly placement: BodyPlacement;
  /** The planet class it is drawn, sized and baked as. */
  readonly surfaceClass: string;
  /**
   * The record it was resolved from, for the Inspector; null for a star drawn from the galaxy's
   * record while the system's own is not in.
   */
  readonly planet: PlanetSummary | null;
  readonly name: string;
  /** The star class a star is drawn as, for its art and glow; null for a planet. */
  readonly starClass: string | null;
  readonly look: BodyLook;
  /** What the source leaves to chance, each drawn as a marker. */
  readonly chance: Chance;
  /** Texture keys for the icon over the disc, the first that renders drawn; none for the disc alone. */
  readonly iconKeys: readonly string[];
  /** The same while the disc is large on screen: the class's large icon, then its small one. */
  readonly largeIconKeys: readonly string[];
  /** The haze the class draws outside the limb; null for a class with none, and for a star. */
  readonly atmosphere: Atmosphere | null;
  /** Whether it is drawn with a ring: one it has, or one a known class leaves to chance. */
  readonly ring: boolean;
  readonly moon: boolean;
  /** The owner's map colour on a colony, which its plate shows; null for any other body. */
  readonly colony: number | null;
  /** What its deposits yield, per resource, as the Details layer shows them. */
  readonly resources: readonly ResourceRow[];
  /**
   * A colony's plate and owner's flag, and its megastructure, dig site, anomaly and pre-FTL
   * icons, as the Details layer shows a system's.
   */
  readonly marks: BodyMarks;
  /** Its orbit's radius as the readouts show it; null for a body with no ring. */
  readonly readout: RadiusReadout | null;
}

/** A body's orbit radius, as its radius line reads it. */
export interface RadiusReadout {
  /** The disc standing where its ring is centred, which its radius line starts clear of; 0 for none. */
  readonly hub: number;
  /** The radius, or a band's two ends. */
  readonly text: string;
}

/** What a scenario leaves to chance about a body; a save leaves nothing. */
export interface Chance {
  /** Its orbit is a draw between two radii. */
  readonly orbit: boolean;
  /** Its angle turns on from the body before it by a draw between two angles. */
  readonly angle: boolean;
  /** Its class is a draw: a random class, a planet list or the empire's ideal class. */
  readonly planetClass: boolean;
  /** Whether it has a ring is left to its class's chance. */
  readonly ring: boolean;
  /**
   * The game may not place it: a copy past the low end of its block's count, a body round one, or
   * a body at some of whose orbits no class it can roll fits.
   */
  readonly mayNotSpawn: boolean;
  /** The game never places it: no class it can roll fits any orbit it can land at. */
  readonly never: boolean;
}

const NO_CHANCE: Chance = Object.freeze({
  orbit: false,
  angle: false,
  planetClass: false,
  ring: false,
  mayNotSpawn: false,
  never: false,
});

/** A planet class's atmosphere, as its definition gives it. */
export interface Atmosphere {
  readonly color: number;
  readonly intensity: number;
  readonly width: number;
}

const NOTHING: never[] = [];

/** The class a body is drawn as, and whether it is left to a draw. */
interface DrawnClass {
  planetClass: string;
  /** The star class a star is drawn as; null for a planet. */
  starClass: string | null;
  drawn: boolean;
  /** The model a save names for a planet, drawn in place of its class's; null for none. */
  model: string | null;
  /** The texture key of the model drawn in place of its disc; null for a body drawn as a disc. */
  bodyModel: string | null;
  /** The planet's id, which a shattered class breaks by; null for a star. */
  id: number | null;
}

type BodyArt = Pick<
  SceneBody,
  "surfaceClass" | "starClass" | "look" | "iconKeys" | "largeIconKeys" | "atmosphere"
>;

/** What a body's art is read from. */
type ArtSources = Pick<SystemSources, "planetClasses" | "starClasses">;

interface KeptArt {
  drawn: DrawnClass;
  planetClasses: SystemSources["planetClasses"];
  starClasses: SystemSources["starClasses"];
  art: BodyArt;
}

/** Each record's art as last worked out, so a body that only moved keeps its art objects. */
const keptArt = new WeakMap<PlanetSummary, KeptArt>();

/** `freshArt`, the same objects again while the record, its class and the classes stand. */
function artOf(drawn: DrawnClass, src: ArtSources, planet: PlanetSummary | null): BodyArt {
  const kept = planet === null ? undefined : keptArt.get(planet);
  if (
    kept &&
    kept.drawn.planetClass === drawn.planetClass &&
    kept.drawn.starClass === drawn.starClass &&
    kept.drawn.drawn === drawn.drawn &&
    kept.drawn.model === drawn.model &&
    kept.drawn.bodyModel === drawn.bodyModel &&
    kept.drawn.id === drawn.id &&
    kept.planetClasses === src.planetClasses &&
    kept.starClasses === src.starClasses
  ) {
    return kept.art;
  }
  const art = freshArt(drawn, src);
  if (planet !== null) {
    keptArt.set(planet, {
      drawn,
      planetClasses: src.planetClasses,
      starClasses: src.starClasses,
      art,
    });
  }
  return art;
}

/** Each record's resource rows as last worked out, so a body that only moved keeps its rows. */
const keptRows = new WeakMap<
  PlanetSummary,
  { icons: SystemSources["resourceIcons"]; rows: readonly ResourceRow[] }
>();

function rowsOf(planet: PlanetSummary, icons: SystemSources["resourceIcons"]) {
  const kept = keptRows.get(planet);
  if (kept?.icons === icons) return kept.rows;
  const rows = planetResourceRows(planet, icons);
  keptRows.set(planet, { icons, rows });
  return rows;
}

function atmosphereOf(view: PlanetClassView | undefined): Atmosphere | null {
  const {
    atmosphere_color: hex,
    atmosphere_intensity: intensity,
    atmosphere_width: width,
  } = view ?? {};
  if (!hex || intensity == null || width == null) return null;
  const color = Number.parseInt(hex.slice(1), 16);
  return Number.isNaN(color) ? null : { color, intensity, width };
}

/** A star's art is its star class's; a planet's is its class's icons and haze, none for a draw. */
function freshArt(
  { planetClass, starClass, drawn, model, bodyModel, id }: DrawnClass,
  src: ArtSources,
): BodyArt {
  if (starClass !== null) {
    const look = bodyLook({ planetClass, starClass, starClasses: src.starClasses, drawn });
    const view = src.starClasses.get(starClass);
    const iconKeys = view?.texture_key ? [view.texture_key] : [];
    return {
      surfaceClass: planetClass,
      starClass,
      look,
      iconKeys,
      largeIconKeys: iconKeys,
      atmosphere: null,
    };
  }
  const view = drawn ? undefined : src.planetClasses.get(planetClass);
  const seed = view?.shattered === true ? id : null;
  const look = bodyLook({
    planetClass,
    starClass: null,
    drawn,
    flat: view?.flat_art === true,
    hidden: view?.hidden_model === true,
    asteroid: view?.asteroid === true,
    model,
    shatterSeed: seed,
    bodyModel,
    segment: view?.ringworld === true,
  });
  const sprite = view?.icon_sprite ? [`sprite:${view.icon_sprite}`] : [];
  const small = view?.hidden_model === true ? [...sprite, ...PLANET_ICON_KEYS] : sprite;
  const large = view?.icon_large_sprite ? [`sprite:${view.icon_large_sprite}`, ...small] : small;
  return {
    surfaceClass: planetClass,
    starClass: null,
    look,
    iconKeys: small,
    largeIconKeys: large,
    atmosphere: look.shattered ? null : atmosphereOf(view),
  };
}

/** How far apart the stars of a system still loading stand, in discs of the largest. */
const CLUSTER_SPREAD = 4;

/** The system's star class, for a star that names none of its own; none outside a galaxy. */
function systemStar(src: Pick<SystemSources, "node">): string {
  return src.node ? drawnStarClass(src.node) : "";
}

/**
 * The stars the galaxy lists for a system, drawn about the centre until its own record lands:
 * with none listed, every star of its star class.
 */
function galaxyStars(src: Pick<SystemSources, "node" | "scales"> & ArtSources): SceneBody[] {
  const isStar = (c: string) => isStarBody(c, src.planetClasses, src.starClasses);
  const listed = (src.node?.bodies ?? []).filter((b) => isStar(b.class));
  const system = systemStar(src);
  const keys = src.starClasses.get(system)?.planet_keys ?? [];
  const stars =
    listed.length > 0
      ? listed
      : (keys.length > 0 ? keys : [STAR_BODY_CLASS]).map((c) => ({ class: c, size: null }));
  const singles = singleStarClasses(src.starClasses);
  const discs = stars.map((s) =>
    discRadius(s.size, { star: true, view: src.planetClasses.get(s.class), scales: src.scales }),
  );
  const spread = CLUSTER_SPREAD * Math.max(...discs);
  const places = clusterOffsets(stars.length);
  return stars.map((star, i) => {
    const place = places[i];
    const placement: BodyPlacement = {
      id: -1 - i,
      x: place.dx * spread,
      y: place.dy * spread,
      disc: discs[i],
      star: true,
      moon: false,
      parent: null,
      ring: null,
      ownLine: false,
      angle: 0,
      light: null,
      band: null,
      turn: null,
      radius: null,
    };
    const starClass = singles.get(star.class)?.key ?? system;
    return {
      placement,
      planet: null,
      name: "",
      moon: false,
      colony: null,
      ring: false,
      chance: NO_CHANCE,
      resources: NOTHING,
      marks: NO_MARKS,
      readout: null,
      ...artOf(
        {
          planetClass: star.class,
          starClass,
          drawn: false,
          model: null,
          bodyModel: null,
          id: null,
        },
        src,
        null,
      ),
    };
  });
}

function colonyColor(planet: PlanetSummary, ownership: Ownership): number | null {
  if (!isColony(planet) || planet.owner === null) return null;
  return ownership.table.get(planet.owner)?.colors.outline ?? null;
}

function chanceOf(placement: BodyPlacement, planet: PlanetSummary, drawn: boolean): Chance {
  return {
    orbit: placement.band !== null,
    angle: placement.turn !== null && placement.turn.step.min !== placement.turn.step.max,
    planetClass: drawn,
    ring: !placement.star && !drawn && planet.ring === null,
    mayNotSpawn: maySpawn(planet.spawn) || neverSpawns(planet.spawn),
    never: neverSpawns(planet.spawn),
  };
}

/** The largest disc standing at each point, keyed by `pointKey`. */
function discsByPoint(placements: readonly BodyPlacement[]): Map<string, number> {
  const discs = new Map<string, number>();
  for (const { x, y, disc } of placements) {
    const key = pointKey(x, y);
    discs.set(key, Math.max(discs.get(key) ?? 0, disc));
  }
  return discs;
}

function pointKey(x: number, y: number): string {
  return `${x},${y}`;
}

/** A body's radius readout; its ring's centre is never its own point, since its radius is above 0. */
function readoutOf(
  placement: BodyPlacement,
  discs: ReadonlyMap<string, number>,
): RadiusReadout | null {
  const { ring, radius } = placement;
  if (!ring || !radius) return null;
  return { hub: discs.get(pointKey(ring.cx, ring.cy)) ?? 0, text: boundsText(radius) };
}

/** A body's name in the scene: the name the game gives it, at its lowest numeral. */
function bodyLabel(src: Pick<SystemSources, "givenNames" | "names">, planet: PlanetSummary) {
  return shownBodyName(planet, src.givenNames, src.names);
}

/** The fields of the system's sources its bodies are drawn from. */
export const BODY_KEYS = [
  "node",
  "details",
  "rolledLayout",
  "planetClasses",
  "starClasses",
  "names",
  "givenNames",
  "ownership",
  "countries",
  "resourceIcons",
  "scales",
] as const;

/** The bodies `layout` places; while `structuresShown` that layer draws their megastructures. */
export function sceneBodies(
  src: Pick<SystemSources, (typeof BODY_KEYS)[number]>,
  layout: SystemLayout,
  structuresShown: boolean,
): SceneBody[] {
  const details = src.details;
  if (details === null || (src.rolledLayout && details.planets.length === 0)) {
    return galaxyStars(src);
  }
  const planets = new Map(details.planets.map((p) => [p.id, p]));
  const system = systemStar(src);
  const discs = discsByPoint(layout.bodies);
  // The structures layer draws the megastructures in place of their name icons.
  const marked = structuresShown ? { ...details, megastructures: NOTHING } : details;
  return layout.bodies.flatMap((placement) => {
    const planet = planets.get(placement.id);
    if (!planet) return [];
    const drawn = !placement.star && planet.drawn === true;
    const starClass = placement.star ? (planet.star_class ?? system) : null;
    // A rolled body has no point of its own, so it turns from where the roll draws it.
    const turnedFrom = src.rolledLayout ? ([placement.x, placement.y] as const) : null;
    const bodyModel =
      placement.star || drawn
        ? null
        : bodyModelKey(
            src.planetClasses.get(planet.class),
            planet,
            planet.layout?.at ?? turnedFrom,
          );
    return [
      {
        placement,
        planet,
        name: bodyLabel(src, planet),
        moon: placement.moon,
        colony: colonyColor(planet, src.ownership),
        ring: !placement.star && (planet.ring === true || (planet.ring === null && !drawn)),
        chance: chanceOf(placement, planet, drawn),
        resources: rowsOf(planet, src.resourceIcons),
        marks: bodyMarks(planet, src.countries, marked, src.names),
        readout: readoutOf(placement, discs),
        ...artOf(
          {
            planetClass: planet.class,
            starClass,
            drawn,
            model: planet.entity_name ?? null,
            bodyModel,
            id: planet.id,
          },
          src,
          planet,
        ),
      },
    ];
  });
}
