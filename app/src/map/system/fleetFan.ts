import type { FleetSummary } from "../../generated/FleetSummary";
import type { Pt } from "../../lib/geometry/pt";

/** Fleets within this many save units share a point: under half a map icon at any zoom. */
const SHARED_POINT = 0.5;
/** Between two fanned icons' middles, in screen pixels: a map icon, a little overlapped. */
const FAN_STEP_PX = 20;
/** The most icons side by side before the fan starts another row. */
const FAN_ACROSS = 5;

type Placed = FleetSummary & { readonly at: [number, number] };

/**
 * How far each fleet that shares its point with another is drawn off it, in screen pixels right
 * and down, by id.
 */
export function fleetFan(fleets: readonly Placed[]): Map<number, Pt> {
  const groups: Placed[][] = [];
  for (const fleet of [...fleets].sort((a, b) => a.id - b.id)) {
    const [x, y] = fleet.at;
    const near = ([{ at }]: Placed[]) => Math.hypot(at[0] - x, at[1] - y) <= SHARED_POINT;
    const group = groups.find(near);
    if (group) group.push(fleet);
    else groups.push([fleet]);
  }
  const fan = new Map<number, Pt>();
  for (const group of groups.filter((g) => g.length > 1)) {
    const rows = Math.ceil(group.length / FAN_ACROSS);
    group.forEach(({ id }, i) => {
      const row = Math.floor(i / FAN_ACROSS);
      const across = Math.min(FAN_ACROSS, group.length - row * FAN_ACROSS);
      fan.set(id, {
        x: ((i % FAN_ACROSS) - (across - 1) / 2) * FAN_STEP_PX,
        y: (row - (rows - 1) / 2) * FAN_STEP_PX,
      });
    });
  }
  return fan;
}
