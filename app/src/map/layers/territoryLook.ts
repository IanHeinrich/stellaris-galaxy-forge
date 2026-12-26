import type { BandWidths } from "../../lib/geometry/territories";
import { mixColor } from "../../lib/visual/color";
import { inGameColor, onScreen, seenThrough } from "./regionPainter";

/**
 * The game's camera distance per unit of map scale: its 35° field of view over a 1440 px tall
 * screen. The border shader blends by this distance over 1600, saturating when zoomed out.
 */
const CAMERA_DISTANCE_PER_SCALE = 720 / Math.tan((17.5 * Math.PI) / 180);
const CAMERA_DISTANCE_FULL = 1600;
/**
 * The game's fill deepens as the camera pulls back, from 0.15 opaque in light close up to solid
 * at 0.57 of the shader's distance.
 */
const FILL_OPACITY_NEAR = 0.15;
const FILL_SOLID_AT = 0.57;
/** The alpha of a solid fill, which leaves the nebulae and zones beneath it visible. */
const FILL_ALPHA = 0.78;
/** The map's background, which the fill's colour allows for. */
const SPACE = 0x05070d;
/** The dust's white haze over a territory is thickest at 0.61 of the shader's distance. */
const HAZE = 0.03;
const HAZE_AT = 0.61;
const HAZE_SPREAD = 0.2;
/**
 * The border band lies inside its own territory, so neighbours' bands sit side by side. The
 * game's widens in world units as the camera pulls back, from about 2.3 close up to 5.4 zoomed out.
 * These are its widths where the field falls as steeply as round a lone system.
 */
const BAND_NEAR_WORLD = 1.6;
const BAND_FAR_WORLD = 5.9;
/** The outer quarter of the band is darkened, the seam between two neighbours: a band of its own. */
const SEAM_SHARE = 0.25;
const GAP_DARKEN = 0.4;
/**
 * Under the precursor regions a territory is grey, because its coloured band and fill read as one
 * more region.
 */
const UNDER_PRECURSORS_GREY = 0x6b7079;

/** The border shader's camera-distance factor at `unitsPerPixel`: 0 close up, 1 zoomed out. */
function cameraFar(unitsPerPixel: number): number {
  return Math.min(1, (CAMERA_DISTANCE_PER_SCALE * unitsPerPixel) / CAMERA_DISTANCE_FULL);
}

/** How opaque the game's fill is at camera factor `far`, in the light the game blends in. */
function fillOpacity(far: number): number {
  const t = Math.min(1, far / FILL_SOLID_AT);
  return FILL_OPACITY_NEAR + (1 - FILL_OPACITY_NEAR) * t * t * (3 - 2 * t);
}

function haze(far: number): number {
  return HAZE * Math.exp(-(((far - HAZE_AT) / HAZE_SPREAD) ** 2));
}

/** How the territories look at a zoom: each colour as the game shows it at the camera's distance. */
export class TerritoryLook {
  /** World units per screen pixel, as `strokeUnit` snaps them. */
  unit = 1;
  /** Whether the precursor regions show over the territories. */
  underPrecursors = false;

  /** The alpha of every fill. */
  fillAlpha(): number {
    return FILL_ALPHA * onScreen(fillOpacity(cameraFar(this.unit)));
  }

  /** `color` as in the game, or one grey for every empire while the precursor regions show. */
  shown(color: number, opacity = 1): number {
    if (this.underPrecursors) return UNDER_PRECURSORS_GREY;
    return inGameColor(color, opacity, haze(cameraFar(this.unit)));
  }

  /** What a white fill is tinted to show `color` at `fillAlpha`. */
  fillTint(color: number): number {
    const target = this.shown(color, fillOpacity(cameraFar(this.unit)));
    return this.underPrecursors ? target : seenThrough(target, this.fillAlpha(), SPACE);
  }

  /** What the white rim in the gaps between territories is tinted for a border of `color`. */
  gapTint(color: number): number {
    return mixColor(this.shown(color), 0x000000, GAP_DARKEN);
  }

  bandWidths(): BandWidths {
    const band = BAND_NEAR_WORLD + (BAND_FAR_WORLD - BAND_NEAR_WORLD) * cameraFar(this.unit);
    return { band, seam: band * SEAM_SHARE };
  }
}
