import { bypassIconKey } from "../../lib/details/icons";
import { wormholeLabel, wormholePlateName } from "../../lib/details/labels";
import {
  DRAG_HINTS,
  GEOMETRY_REASONS,
  isNaturalWormhole,
  type LayoutOverride,
  type SceneEditing,
} from "../../lib/details/orbitIntent";
import type { Pt } from "../../lib/geometry/pt";
import { t } from "../../lib/i18n";
import type { Tip } from "../layers/details/Hover";
import type { SystemContext } from "./context";
import { grabOf, NO_MARKS } from "./drag";
import { FreeDrag } from "./freeDrag";
import type { SystemSources } from "./sources";

/** A save's wormhole or shroud tunnel, drawn at its point about the centre. */
export interface SceneWormhole {
  readonly id: number;
  /** Where it is drawn, a drag's preview included, in save units. */
  readonly x: number;
  readonly y: number;
  /** Where the save puts it. */
  readonly saved: { readonly x: number; readonly y: number };
  /** It is a natural wormhole; anything else, a shroud tunnel say, stays where it is. */
  readonly natural: boolean;
  /** A drag moves it: a natural wormhole, where the source may be edited. */
  readonly movable: boolean;
  /** "Wormhole to Sol", as its tooltip names it. */
  readonly name: string;
  /** "Hraztan Wormhole", its name plate's text. */
  readonly plateName: string;
  /** The texture key of the game's map glyph for its kind, shown at the end of its plate. */
  readonly iconKey: string | null;
}

const NOTHING: never[] = [];

/** The fields of the system's sources its wormholes are drawn from. */
export const WORMHOLE_KEYS = ["details", "systems", "node", "nodeName", "bypassKinds"] as const;

export function sceneWormholes(
  src: Pick<SystemSources, (typeof WORMHOLE_KEYS)[number]>,
  shown: boolean,
  editing: SceneEditing,
  moved: LayoutOverride["wormholes"],
): SceneWormhole[] {
  if (!shown || !src.details) return NOTHING;
  const hereName = src.node ? src.nodeName(src.node.name) : "";
  return src.details.wormholes.map((w) => {
    const partner = w.partner === null ? undefined : src.systems.get(w.partner);
    const partnerName =
      w.partner === null ? null : partner ? src.nodeName(partner.name) : `#${w.partner}`;
    const at = moved?.get(w.id) ?? w;
    return {
      id: w.id,
      x: at.x,
      y: at.y,
      saved: { x: w.x, y: w.y },
      natural: isNaturalWormhole(w),
      movable: editing.wormholes.has(w.id),
      name: wormholeLabel(w.kind, partnerName),
      plateName: wormholePlateName(hereName, w.kind),
      iconKey: bypassIconKey(w.kind, src.bypassKinds),
    };
  });
}

/** A wormhole's tooltip: its name, and how it moves or why it stays. */
export function wormholeTip(hole: SceneWormhole): Tip {
  const hint = hole.movable
    ? t(DRAG_HINTS.movableWormhole)
    : hole.natural
      ? null
      : t(GEOMETRY_REASONS.lockedWormhole);
  return { title: hole.name, lines: hint === null ? [] : [hint] };
}

/** The drag of wormhole `id`, pressed at `from`, or null when it may not move. */
export function wormholeDrag(
  frame: Pick<SystemContext, "id" | "wormholes">,
  id: number,
  from: Pt,
): FreeDrag | null {
  const system = frame.id;
  const wormhole = frame.wormholes.find((w) => w.id === id);
  if (system === null || !wormhole?.movable) return null;
  return new FreeDrag({
    at: wormhole,
    grab: grabOf(wormhole, from),
    marks: { ...NO_MARKS, wormhole: id },
    hint: DRAG_HINTS.wormhole,
    intent: ({ radius, angle }) => ({ kind: "moveWormhole", system, wormhole: id, radius, angle }),
  });
}
