import { stampsAlong } from "../../lib/brush/stroke";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import { ownerChange, ownerLabel } from "../../lib/territoryCopy";
import type { SystemNode } from "../../generated/SystemNode";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useToolStore } from "../../store/toolStore";
import type { Camera } from "../Camera";
import type { DrawnPositions } from "../drawnPositions";
import { OwnedTooltip } from "../ownedTooltip";
import { systemReach } from "../picking";
import type { TerritoryIntent } from "./MapIntent";

/**
 * What the Territory tool asks of the map: a stroke takes every system its path comes as close to
 * as a click would have to, and the tooltip names the system at rest under the pointer, who has it
 * and who it is marked for.
 */
export class MarkStrokes implements TerritoryIntent {
  private readonly tip = new OwnedTooltip();
  /** Where the held stroke got to, in pick space; null between strokes. */
  private last: Pt | null = null;

  constructor(
    private readonly cam: Camera,
    private readonly drawn: DrawnPositions,
  ) {}

  markSystem(id: number): void {
    useToolStore.getState().markSystem(id);
  }

  sweepMarks(x: number, y: number): void {
    const grid = this.drawn.pickGrid();
    if (!grid) return;
    const at = this.drawn.toPick({ x, y });
    const reach = systemReach(this.cam.scale);
    const ids: number[] = [];
    for (const stamp of stampsAlong(this.last, at, reach)) {
      const under: SystemNode[] = [];
      grid.forEachWithin(stamp.x, stamp.y, reach, (system) => under.push(system));
      const far = (s: SystemNode) => (s.x - stamp.x) ** 2 + (s.y - stamp.y) ** 2;
      for (const { id } of under.sort((a, b) => far(a) - far(b))) ids.push(id);
    }
    this.last = at;
    // Each system once, so one crossed twice isn't seen as marked already.
    useToolStore.getState().sweepMarks([...new Set(ids)]);
  }

  endMarks(cancelled: boolean): void {
    this.last = null;
    useToolStore.getState().endMarkStroke(cancelled);
  }

  /** Names `system` at (sx, sy) in map-area pixels; null takes the tooltip down. */
  hoverMark(system: number | null, sx: number, sy: number): void {
    const galaxy = useGalaxyStore.getState();
    const node = system === null ? undefined : galaxy.systems.get(system);
    if (!node) {
      this.tip.hide();
      return;
    }
    const to = useToolStore.getState().marks.get(node.id);
    const owner =
      to === undefined
        ? ownerLabel(node.owner, galaxy.countryName)
        : ownerChange(node.owner, to, galaxy.countryName);
    const title = t("map.territory.system", { system: galaxy.systemName(node.id), owner });
    this.tip.show({ x: sx, y: sy, title, lines: [] });
  }
}
