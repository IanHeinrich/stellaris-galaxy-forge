import type { ClusterMember } from "../generated/ClusterMember";
import type { ClusterPick } from "../generated/ClusterPick";
import type { ClusterRoll } from "../generated/ClusterRoll";
import type { SpecialPick } from "../generated/SpecialPick";
import type { LayoutAdd } from "./addSystem";
import { messageText, t, type MessageKey, type MessageRef } from "./i18n";
import { initializerLabel } from "./initializer/initializerLabels";
import { FollowGround, type ImageOfNew, type PlacementGround } from "./placement/ground";
import { placedLanes, provisionalId, provisionalIndex } from "./placement/lanes";
import { LEAST_SPACING, MOST_SPACING } from "./placement/limits";

/** A special system the "Add a system" window lists: one layout, or a cluster of several systems placed together. */
export type SpecialEntry =
  { kind: "layout"; pick: SpecialPick } | { kind: "cluster"; pick: ClusterPick };

/** The key the window's pins, recents and highlight name a special system by. */
export function specialKey(entry: SpecialEntry): string {
  return entry.kind === "layout" ? entry.pick.layout.key : `cluster:${entry.pick.cluster.key}`;
}

/** Its name. */
export function specialLabel(entry: SpecialEntry): string {
  return messageText(entry.kind === "layout" ? entry.pick.layout.label : entry.pick.cluster.label);
}

/** The special systems a document offers: the clusters, then the layouts. */
export function specialEntries(
  layouts: readonly SpecialPick[],
  clusters: readonly ClusterPick[],
): SpecialEntry[] {
  return [
    ...clusters.map((pick) => ({ kind: "cluster" as const, pick })),
    ...layouts.map((pick) => ({ kind: "layout" as const, pick })),
  ];
}

/** A highlighted cluster's places: being rolled, rolled, or why they could not be. */
export type ClusterRollState =
  { kind: "rolling" } | { kind: "rolled"; roll: ClusterRoll } | { kind: "failed"; reason: string };

export const CLUSTER_ROLLING: MessageKey = "edits.special_picks.rolling";

/**
 * What the window calls a member: the name the add writes, or where the game names the system
 * itself, as a scenario's statement leaves it to, its layout as the initializer browser lists it.
 */
export function memberName(member: ClusterMember, how: LayoutAdd["kind"]): string {
  return how === "built" ? member.name : initializerLabel(member.layout);
}

/**
 * Why the cluster rolled as `state` cannot be placed: the first refused member, by name; null when
 * it can. With no roll yet, it is still being rolled.
 */
export function clusterRefusal(state: ClusterRollState | null): string | null {
  switch (state?.kind) {
    case undefined:
    case "rolling":
      return t(CLUSTER_ROLLING);
    case "failed":
      return state.reason;
    case "rolled": {
      for (const { name, refused } of state.roll.members) {
        if (refused !== null) {
          return t("edits.special_picks.member_refused", { name, why: refused });
        }
      }
      return null;
    }
  }
}

/** A system an add would make: where it stands, its star class once rolled, and why its place is refused. */
export interface NewPlace {
  x: number;
  y: number;
  star_class: string | null;
  refused: string | MessageRef | null;
}

/** The systems an add would make, and the lanes between them by index, which the add lays. */
export interface NewSystems {
  places: readonly NewPlace[];
  lanes: ReadonlyArray<readonly [number, number]>;
}

/** A lane from new system `index` to the existing system `system`. */
export type Link = [index: number, system: number];

/** A cluster's roll as the systems it adds. */
export function rolledSystems({ members, lanes }: ClusterRoll): NewSystems {
  return { places: members, lanes };
}

const NO_SYMMETRY: ImageOfNew = () => null;

/**
 * The lanes that join `added` to the existing systems near it, as the Shape tool's New and nearby
 * lanes are laid: meshed at the Lane density, crossing no lane, the new systems' own included, and
 * reaching `LANE_REACH` times as far as the existing system nearest them stands.
 */
export function specialLinks(added: NewSystems, ground: PlacementGround, density: number): Link[] {
  const points = added.places.map(({ x, y }) => ({ x, y }));
  let nearest = Infinity;
  for (const p of points) {
    const near = ground.grid.nearestSystem(p.x, p.y, MOST_SPACING);
    if (near) nearest = Math.min(nearest, Math.hypot(near.x - p.x, near.y - p.y));
  }
  if (!Number.isFinite(nearest)) return [];
  const own = added.lanes.map(([a, b]) => ({
    a: { id: provisionalId(a), ...points[a] },
    b: { id: provisionalId(b), ...points[b] },
  }));
  const pairs = placedLanes({
    points,
    base: points.length,
    mode: "nearby",
    density,
    spacing: Math.max(nearest, LEAST_SPACING),
    ground: own.length > 0 ? new FollowGround(ground, own) : ground,
    imageOfNew: NO_SYMMETRY,
    keep: (a, b) => a < 0 !== b < 0,
    islandSeed: null,
  });
  return pairs.map(([a, b]): Link => [provisionalIndex(Math.min(a, b)), Math.max(a, b)]);
}
