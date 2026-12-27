import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetClassView } from "../../../generated/PlanetClassView";
import { discRadius, type BodyScales } from "../../../lib/details/discs";
import { starFlare } from "../../../lib/visual/starGlyphs";
import { keptMount } from "../../still/stillRenderer";
import { lightReach } from "../layers/starLight";
import { EDGE_PX } from "./framing";
import { SystemPicture } from "./SystemPicture";

/** The disc radius the star is given, in save units: well past the least the system view draws. */
const DISC = 60;
/** A `planet_size` large enough that no least disc comes into `discRadius`. */
const LARGE = 1000;
/** No id of a body or a system in any document. */
const ID = -1;
const UNNAMED = { key: "", literal: true, variables: [] };

/** The star class and the body a lone star is drawn from. */
export interface LoneStar {
  planetClass: string;
  /** The class a system of that star alone has, which gives its light. */
  starClass: string;
  view: PlanetClassView | undefined;
}

/** A system of nothing but `star`, which the system view's layers draw as large as they are given room. */
export function starAlone(star: LoneStar, scales: BodyScales): PlacedSystem {
  const size = (DISC * LARGE) / discRadius(LARGE, { star: true, view: star.view, scales });
  return {
    node: {
      id: ID,
      name: UNNAMED,
      x: 0,
      y: 0,
      star_class: star.starClass,
      lanes: [],
      nebula: null,
      bypass_ids: [],
      planet_count: 1,
      initializer: "",
      marauder: null,
      spawn_weight: null,
      spawn_modifiers: [],
      spawn_script: null,
      spawn_design: null,
      fe_zone: null,
      wormhole_pair: null,
      fe_link: { custom: false, id: null, to: [] },
      prevented: [],
      position_range: false,
      flags: [],
      owner: null,
      added: false,
    },
    details: {
      id: ID,
      resources: [],
      planets: [
        {
          id: ID,
          class: star.planetClass,
          name: UNNAMED,
          name_key: "",
          colonised: false,
          capital: false,
          habitable: null,
          owner: null,
          moon: false,
          role: "primary",
          pre_ftl: false,
          size,
          orbit: 0,
          deposits: [],
          deposit_keys: [],
          pops: 0,
          parent: null,
          layout: {
            orbit: { min: 0, max: 0 },
            at: [0, 0],
            size: { min: size, max: size },
            orbit_step: null,
            angle_step: null,
            turns_from: null,
          },
          ring: false,
          own_line: false,
          kept_line: null,
          star_class: star.starClass,
          drawn: false,
        },
      ],
      starbase: null,
      other_starbases: [],
      fleets: { fleet_count: 0, military_count: 0, ship_count: 0, military_power: 0 },
      fleets_present: [],
      megastructures: [],
      sites: [],
      with_game_data: true,
      belts: [],
      inner_radius: null,
      wormholes: [],
      orbit_lines: [],
    },
    roll: null,
  };
}

/** The disc radii a close-up keeps in view to each side; a longer light fades out before its end. */
const CLOSE_UP = 4;

/** How many times larger than its whole light `star` is shown, so one with long jets isn't a dot. */
export function closeUp({ starClass }: LoneStar): number {
  return Math.max(1, lightReach(starFlare(starClass)) / CLOSE_UP);
}

/** How wide the hole of a lone black hole is drawn, as a CSS length inside its picture's container. */
export const HOLE_WIDTH = `calc((100cqmin - ${2 * EDGE_PX}px) / ${lightReach(null, true)})`;

/** The picture of one star, with layers of its own so that it takes no other window's picture. */
export const starPicture = keptMount((renderer) => new SystemPicture(renderer));
