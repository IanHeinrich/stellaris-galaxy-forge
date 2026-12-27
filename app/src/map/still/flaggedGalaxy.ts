import type { SystemNode } from "../../generated/SystemNode";
import type { Pt } from "../../lib/geometry/pt";
import { sampleGalaxy, type GalaxySample } from "./SampleGalaxy";
import type { StillMount } from "./stillRenderer";

/** What is kept clear round the galaxy, in pixels. */
const EDGE_PX = 10;
/** The most pixels to a world unit, for a galaxy of very few systems. */
const MOST_SCALE = 1;

/** Every system of a galaxy, and where those with a flag stand. */
export interface FlaggedGalaxy {
  readonly systems: readonly SystemNode[];
  readonly marked: readonly Pt[];
}

/** The whole galaxy for a still `width` by `height`, its stars untinted so the marked ones show. */
export function wholeGalaxy(
  { systems, marked }: FlaggedGalaxy,
  width: number,
  height: number,
): GalaxySample {
  let [left, right, top, bottom] = [Infinity, -Infinity, Infinity, -Infinity];
  for (const { x, y } of systems) {
    [left, right] = [Math.min(left, x), Math.max(right, x)];
    [top, bottom] = [Math.min(top, y), Math.max(bottom, y)];
  }
  return {
    systems,
    named: new Set(),
    planned: [],
    spots: marked,
    layers: ["systems"],
    over: { starTints: false },
    centre: { x: (left + right) / 2, y: (top + bottom) / 2 },
    scale: Math.min(
      (width - 2 * EDGE_PX) / Math.max(right - left, Number.MIN_VALUE),
      (height - 2 * EDGE_PX) / Math.max(bottom - top, Number.MIN_VALUE),
      MOST_SCALE,
    ),
  };
}

/** The shared sample, showing the whole of a galaxy at the size of the canvas it is drawn in. */
export async function flaggedGalaxy(): Promise<StillMount<FlaggedGalaxy>> {
  const still = await sampleGalaxy();
  return {
    show: (galaxy, frame) => still.show(wholeGalaxy(galaxy, frame.width, frame.height), frame),
    leave: (canvas) => still.leave(canvas),
  };
}
