/**
 * How the system view draws a class, read from its key once the scene has resolved which class a
 * body is. The layers draw from what this gives and never from a key.
 */
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { StarClassView } from "../../generated/StarClassView";
import { singleStarClasses, type StarFacts } from "../../lib/details/starBody";
import { classOfStarModel } from "../../lib/details/planetModel";
import { PLANET_ICON_KEYS, planetTint, shatteredDiscKey } from "../../lib/details/icons";
import { modelKey } from "../../lib/megastructures/structures";
import { brightest } from "../../lib/visual/color";
import { starFlare, starGlyph, type StarFlare } from "../../lib/visual/starGlyphs";

export const ICY_TINT = 0xbfd9ee;

const NO_STAR_CLASSES: ReadonlyMap<string, StarClassView> = new Map();

/**
 * A tint for each class family `planetTint` leaves to its neutral grey; every other class takes
 * the tint `planetTint` gives it on the galaxy map.
 */
const FAMILY_TINTS: Array<[pattern: RegExp, tint: number]> = [
  [/gas_giant/, 0xc9a26b],
  [/asteroid/, 0x8a8178],
  [/barren/, 0x8c8279],
  [/frozen/, 0xcfe3f0],
  [/toxic/, 0x9bc34a],
  [/molten/, 0xd9623b],
];

/**
 * The game's asteroid kinds share one icon and differ only in their models; a glaze of the icon
 * added over itself in the kind's colour tells them apart.
 */
const ASTEROID_GLAZES: Array<[RegExp, number]> = [
  [/ice_asteroid/, ICY_TINT],
  [/crystal_asteroid/, 0xd9b3ff],
];

/** What a star's save lends it by naming another star's model: that star's hole or flare. */
export interface LentLook {
  /** The star class the model is of, or null for a model of none. */
  readonly starClass: string | null;
  /** The colour of the star's own light, which tints what it is lent; null for a class with none. */
  readonly light: number | null;
}

/** How one body is drawn. */
export interface BodyLook {
  /** The disc's colour until its surface or icon lands, and its glow's, outline's and ring's. */
  readonly tint: number;
  /**
   * The texture key of the surface of the model its save names, baked as a disc. Once it lands the
   * body is drawn as that round planet, and all else here says how it is drawn until then or where
   * the model has no surface. A body with a `model` is drawn so only where that cannot be baked, as
   * a planet's cannot. Null for a body that names none.
   */
  readonly named: string | null;
  /**
   * The texture key of that same model in 3D, drawn as wide as the disc where it has no surface: a
   * collided planet's. Null for a body that names none, and for one with a `model`, which is it.
   */
  readonly namedModel: string | null;
  /**
   * Texture keys for its class's surface baked as a disc, the first that renders drawn: of its own
   * numbered model, then of the class's first. None for a `dark` star, a draw or an irregular body.
   */
  readonly surfaceKeys: readonly string[];
  /** Drawn black with its swirl behind it, where every other star shines. */
  readonly blackHole: boolean;
  /**
   * Black in the middle: a black hole, and a star with another's model whose own class has no
   * star's surface to show under it.
   */
  readonly dark: boolean;
  /** The light a pulsar or a neutron star throws off its poles. */
  readonly flare: StarFlare | null;
  /**
   * Its hole or flare is that of a model its save names, not its class's: the star keeps its own
   * surface under the flare, and tints both. Null for a star with its class's own.
   */
  readonly lent: LentLook | null;
  /** Its icon is its own outline, an asteroid's rock or an astral scar's glow: no round shading. */
  readonly irregular: boolean;
  /**
   * Drawn from its icon alone, as the install has no surface to bake into a disc: a habitat, a
   * ring world segment, a broken world or a class whose model draws nothing. Its icon is never
   * blown up far past its own pixels, and a glow behind it keeps it reading as a body when small.
   */
  readonly flat: boolean;
  /** Its surface broken into shards, as the game's model of a shattered world is. */
  readonly shattered: boolean;
  /** Light on a black ground, added as a star's art is: an astral scar. */
  readonly luminous: boolean;
  /** A hard surface that catches a highlight; a gas giant has none. */
  readonly gloss: boolean;
  /** The colour its icon is glazed over itself in, or null. */
  readonly glaze: number | null;
  /**
   * The texture key of the game model drawn in place of its disc, at the model's own size: a
   * habitat's or a ring world segment's. Its disc and icon show while the model bakes or where it
   * cannot, unless `waitsForModel`. Null for any other body.
   */
  readonly model: string | null;
  /**
   * Nothing of it is drawn while its model bakes: a ring world segment, whose disc would stand
   * in unturned. Its disc and icon still show where the model cannot be baked.
   */
  readonly waitsForModel: boolean;
  /** The smallest its disc radius is drawn, in place of `BODY_FLOOR_PX`. */
  readonly floorPx?: number;
  /** The least its haze reaches past the limb, in place of `HAZE_FLOOR_PX`. */
  readonly hazePx?: number;
  /** How large the install draws bodies against their orbits; 1, vanilla's, when it is not given. */
  readonly bodyScale?: number;
}

function classTint(
  planetClass: string,
  starClass: string | null,
  starClasses: ReadonlyMap<string, StarClassView>,
): number {
  if (starClass !== null) return starGlyph(starClass, starClasses).tint;
  for (const [pattern, tint] of FAMILY_TINTS) {
    if (pattern.test(planetClass)) return tint;
  }
  return planetTint(planetClass);
}

/** What `bodyLook` reads of a body. */
export interface LookOf {
  readonly planetClass: string;
  /** The star class a star is drawn as; null for a planet. */
  readonly starClass: string | null;
  /** The install's star classes, which say how many stars `starClass` has. */
  readonly starClasses?: ReadonlyMap<string, StarClassView>;
  /** Its class is left to a draw, with no surface of its own. */
  readonly drawn: boolean;
  /** The install draws its class from its icon alone. */
  readonly flat?: boolean;
  /** Its class's model draws nothing, so it is drawn from its icon alone too. */
  readonly hidden?: boolean;
  /** Its class is an asteroid, as the install's class says. */
  readonly asteroid?: boolean;
  /** Which of its class's numbered models it has, from 0. */
  readonly variant?: number;
  /** The planet's model the save names for it. */
  readonly model?: string | null;
  /**
   * For a star whose save names another star's model: whose hole or flare it has in place of its
   * own class's.
   */
  readonly lent?: LentLook | null;
  /** A star of a class with no star's surface of its own: an astral rift. */
  readonly bare?: boolean;
  /** What breaks a shattered class apart: the planet's id. */
  readonly shatterSeed?: number | null;
  /** The texture key of the model drawn in place of its disc. */
  readonly bodyModel?: string | null;
  /** Its model is a ring world segment's, which nothing stands in for while it bakes. */
  readonly segment?: boolean;
}

/**
 * How a body of `planetClass` is drawn: a star as `starClass`, a body whose class is left to a
 * draw with no surface of its own, and a `flat` or `hidden` class or an asteroid from its icon
 * alone. A planet whose save names a `model` shows that model's surface whatever its class, or the
 * model in 3D where the install gives it no surface, and is drawn as its class where it has
 * neither. A star drawn as a planet is takes such a `model` too. A `bodyModel` goes before them all.
 * A class the install draws broken apart shows its shattered disc, broken as `shatterSeed`, the
 * planet's id, says, so each planet breaks its own way and always the same way.
 */
export function bodyLook({
  planetClass,
  starClass,
  starClasses = NO_STAR_CLASSES,
  drawn,
  flat = false,
  hidden = false,
  asteroid = false,
  variant = 0,
  model = null,
  lent = null,
  bare = false,
  shatterSeed = null,
  bodyModel = null,
  segment = false,
}: LookOf): BodyLook {
  const isHole = (key: string | null) => key !== null && starGlyph(key, starClasses).ring;
  const lights = lent === null ? starClass : lent.starClass;
  const blackHole = isHole(lights);
  const middleless = lent !== null && (bare || isHole(starClass));
  const dark = blackHole || middleless;
  const luminous = /astral_scar/.test(planetClass);
  const planet = starClass === null && !drawn;
  const flatClass = (flat || hidden) && planet && !luminous;
  const shownModel = planet ? bodyModel : null;
  const named = drawn ? null : model;
  const baked = !dark && !drawn && !asteroid && !luminous && !flatClass;
  const seed = planet && baked ? shatterSeed : null;
  const kind = starClass !== null ? "star_disc" : "planet_disc";
  const first = `${kind}:${planetClass}`;
  const discs = planet && variant > 0 ? [`${first}:model${variant + 1}`, first] : [first];
  const classKeys = seed !== null ? [shatteredDiscKey(planetClass, seed)] : discs;
  return {
    tint: (middleless ? lent.light : null) ?? classTint(planetClass, starClass, starClasses),
    named: named !== null ? `planet_model:${named}` : null,
    namedModel: named !== null && bodyModel === null ? modelKey(null, named) : null,
    surfaceKeys: baked ? classKeys : [],
    blackHole,
    dark,
    flare: lights !== null ? starFlare(lights) : null,
    lent,
    irregular: asteroid || luminous || flatClass,
    flat: flatClass,
    shattered: seed !== null,
    luminous,
    gloss: !/gas_giant/.test(planetClass),
    glaze: ASTEROID_GLAZES.find(([pattern]) => pattern.test(planetClass))?.[1] ?? null,
    model: shownModel,
    waitsForModel: shownModel !== null && segment,
  };
}

/**
 * A picture a body is drawn from: its 3D model, the surface of the model it names or that model in
 * 3D, or its class's surface.
 */
export interface ArtStep {
  readonly key: string;
  readonly of: "model" | "named" | "namedModel" | "class";
}

/** What `drawnFrom` reads of a look. */
export type DrawnArt = Pick<BodyLook, "model" | "named" | "namedModel" | "surfaceKeys">;

/**
 * What a body is drawn from, in turn: each only once every one before it is known to fail. Its icon
 * comes after them all.
 */
export function drawnFrom(look: DrawnArt): readonly ArtStep[] {
  const step = (key: string | null, of: ArtStep["of"]): ArtStep[] =>
    key === null ? [] : [{ key, of }];
  return [
    ...step(look.model, "model"),
    ...step(look.named, "named"),
    ...step(look.namedModel, "namedModel"),
    ...look.surfaceKeys.flatMap((key) => step(key, "class")),
  ];
}

/** Whether a body's class is drawn as a ball, with the sphere shading over it. */
export function isBall(look: Pick<BodyLook, "irregular" | "shattered">): boolean {
  return !look.irregular && !look.shattered;
}

/** What a planet's record says of its look, besides its class. */
export interface PlanetOf {
  /** Its id, which a shattered class breaks by. */
  readonly id: number | null;
  /** Its `entity`: which of its class's numbered models it has, from 0. */
  readonly entity: number;
  /** The model its save names for it; null for its class's. */
  readonly model: string | null;
  /** The texture key of the model drawn in place of its disc; null for a body drawn as a disc. */
  readonly bodyModel: string | null;
  /** Its class is left to a draw. */
  readonly drawn?: boolean;
}

/**
 * How a planet of `planetClass`, which the install has as `view`, is drawn, in the system view and
 * wherever else it is pictured. An `entity` past the class's models, as a class change can leave,
 * is drawn as the first.
 */
export function planetLook(
  planetClass: string,
  view: PlanetClassView | undefined,
  { id, entity, model, bodyModel, drawn = false }: PlanetOf,
): BodyLook {
  return bodyLook({
    planetClass,
    starClass: null,
    drawn,
    flat: view?.flat_art === true,
    hidden: view?.hidden_model === true,
    asteroid: view?.asteroid === true,
    variant: entity < (view?.models ?? 0) ? entity : 0,
    model,
    shatterSeed: view?.shattered === true ? id : null,
    bodyModel,
    segment: view?.ringworld === true,
  });
}

/** The colour of the haze `view` has outside its limb, a star's light; null for a class with none. */
export function hazeColour(view: PlanetClassView | undefined): number | null {
  const colour = Number.parseInt(view?.atmosphere_color?.slice(1) ?? "", 16);
  return Number.isNaN(colour) ? null : colour;
}

/** The star class whose hole or flare the star model `model` has; null for a model of none. */
function starOfModel(
  model: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  starClasses: ReadonlyMap<string, StarClassView>,
): string | null {
  const owner = classOfStarModel(model, planetClasses);
  if (owner === undefined) return null;
  return singleStarClasses(starClasses).get(owner.key)?.key ?? null;
}

/** Whether a star shows what the star model `model` adds to it: a hole, or a flare. */
export function showsStarModel(model: string, { planetClasses, starClasses }: StarFacts): boolean {
  const star = starOfModel(model, planetClasses, starClasses);
  return star !== null && (starGlyph(star, starClasses).ring || starFlare(star) !== null);
}

/**
 * How a star of planet class `planetClass`, drawn as `starClass`, looks with the `model` its save
 * names, null for its class's own: a brown dwarf takes a planet's as a planet does, and any other
 * star has the hole or the flare of the star the model is of. It keeps its surface under that, and
 * is dark in the middle where its class has none. Where the install knows neither the star's class
 * nor the model, the star looks as its star class does.
 */
export function starLook(
  {
    planetClass,
    starClass,
    model,
  }: { planetClass: string; starClass: string; model: string | null },
  { planetClasses, starClasses }: StarFacts,
): { look: BodyLook; artClass: string } {
  const view = planetClasses.get(planetClass);
  const bare = view?.astral_rift === true;
  const star = { planetClass, starClass, starClasses, drawn: false, bare };
  const own = { look: bodyLook(star), artClass: starClass };
  if (model === null || view?.star_model === model) return own;
  const modelStar = starOfModel(model, planetClasses, starClasses);
  if (modelStar === null && view === undefined) return own;
  if (modelStar === null && view?.draws_as_planet === true) {
    return { look: bodyLook({ ...star, model }), artClass: starClass };
  }
  const haze = hazeColour(view);
  const lent = { starClass: modelStar, light: haze === null ? null : brightest(haze) };
  return { look: bodyLook({ ...star, lent }), artClass: modelStar ?? starClass };
}

/**
 * The texture keys of a planet class's icon, small and for a body drawn large, the first that
 * renders drawn. A class whose model draws nothing has the planet marker behind its own.
 */
export function planetIconKeys(view: PlanetClassView | undefined): {
  small: readonly string[];
  large: readonly string[];
} {
  const sprite = view?.icon_sprite ? [`sprite:${view.icon_sprite}`] : [];
  const small = view?.hidden_model === true ? [...sprite, ...PLANET_ICON_KEYS] : sprite;
  const large = view?.icon_large_sprite ? [`sprite:${view.icon_large_sprite}`, ...small] : small;
  return { small, large };
}
