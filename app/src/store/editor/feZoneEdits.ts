/** A scenario's fallen empire zones: placing, moving and fitting them, and the systems linked to them. */
import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { FeDirection } from "../../generated/FeDirection";
import type { FeZone } from "../../generated/FeZone";
import type { SystemNode } from "../../generated/SystemNode";
import { msg, t, type MessageKey } from "../../lib/i18n/index";
import { linkedAnchors, linkedTo, linkRefusal, unlinkRefusal } from "../../lib/scenario/feLinks";
import {
  feZoneBlocked,
  feZoneCentre,
  feZoneRefusal,
  firstFreeDirection,
  newFeZone,
  NO_FREE_DIRECTION,
  snapFeZone,
} from "../../lib/scenario/feZone";
import { feZoneOps } from "../../lib/systemsBatch";
import { applyOp, nearestSystem, refused, runEdit, systems } from "./editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { latest } from "../reads";

export const NEEDS_A_SYSTEM: MessageKey = "status.fe_zones.needs_system";

/** What the status bar says when a fit would change no zone. */
export const NOTHING_TO_FIT: MessageKey = "status.fe_zones.nothing_to_fit";

/** What the fit dialog is asked over: the mod's candidate rings and the automatic zones standing now. */
export interface FeZoneFitPrompt {
  candidates: number;
  automatic: number;
}

interface FeZoneFitState {
  prompt: FeZoneFitPrompt | null;
  /** Asks how many automatic zones to fit; nothing is written yet. */
  ask(): Promise<void>;
  cancel(): void;
}

const asks = latest();

export const useFeZoneFitStore = create<FeZoneFitState>((set, get) => ({
  prompt: null,

  async ask() {
    const mine = asks.next();
    let candidates: number;
    try {
      candidates = await ipc.feZoneCandidateCount();
    } catch (e) {
      if (asks.is(mine)) useFileSessionStore.getState().setError(ipc.errorMessage(e));
      return;
    }
    if (!asks.is(mine)) return;
    let automatic = 0;
    for (const system of systems().values()) {
      if (system.fe_zone !== null && !system.fe_zone.preferred) automatic += 1;
    }
    set({ prompt: { candidates, automatic } });
  },

  cancel() {
    asks.next();
    if (get().prompt) set({ prompt: null });
  },
}));

/** Replaces the automatic zones with `count` of the mod's candidates, spread across the map. */
export function fitFeZones(count: number): Promise<boolean> {
  useFeZoneFitStore.getState().cancel();
  return applyOp(
    async () => {
      const entries = await ipc.feZoneFit(count);
      if (entries.length === 0) throw new Error(t(NOTHING_TO_FIT));
      return {
        type: "Batch",
        description: msg("ops.recomputed_fe_zones"),
        ops: feZoneOps(entries),
      };
    },
    { layer: "feZones" },
  );
}

/** Writes the fallen empire zone `id` anchors, or removes it with null. */
export function setFeZone(id: number, zone: FeZone | null): Promise<boolean> {
  return applyOp({ type: "SetFeZone", system: id, zone });
}

/** Writes a zone by hand, shows the rings, and selects the anchor so the inspector shows it. */
function placeFeZone(id: number, zone: FeZone): Promise<boolean> {
  return applyOp(
    { type: "SetFeZone", system: id, zone },
    { layer: "feZones", select: () => ({ system: id }) },
  );
}

/** Gives `id` a zone in the first clear direction at the default distance, and selects it. */
export async function addFeZone(id: number): Promise<boolean> {
  const anchor = systems().get(id);
  if (!anchor) return false;
  const direction = firstFreeDirection(anchor, systems());
  if (direction === null) {
    refused(t(NO_FREE_DIRECTION));
    return false;
  }
  return placeFeZone(id, newFeZone(direction));
}

/** Anchors a zone on the system nearest a world point, its ring snapped to the point. */
export async function addFeZoneAt(point: { x: number; y: number }): Promise<boolean> {
  const anchor = nearestSystem(point);
  if (!anchor) {
    refused(t(NEEDS_A_SYSTEM));
    return false;
  }
  const snapped = snapFeZone(anchor, point);
  const blocked = feZoneBlocked(feZoneCentre(anchor, snapped), systems(), anchor.id);
  if (refused(blocked && feZoneRefusal(blocked, systemName))) return false;
  const zone = anchor.fe_zone ?? newFeZone(snapped.direction, snapped.distance);
  return placeFeZone(anchor.id, { ...zone, ...snapped, preferred: true });
}

/** Moves the ring `id` anchors, keeping its kind; the zone becomes the user's own. */
export async function moveFeZone(
  id: number,
  direction: FeDirection,
  distance: number,
): Promise<boolean> {
  const zone = systems().get(id)?.fe_zone;
  if (!zone) return false;
  return setFeZone(id, { ...zone, direction, distance, preferred: true });
}

/** Writes the zone's whole set of linked systems, and shows the rings once it has. */
async function setFeLinks(
  anchor: number,
  linked: number[],
  refusal: string | null = null,
): Promise<boolean> {
  const set = await runEdit(() => ipc.setFeLinks(anchor, linked), { refusal, layer: "feZones" });
  return set !== null;
}

/** Adds `system` to the systems the mod lays hyperlanes from into the zone `anchor` anchors. */
export function linkToFeZone(anchor: number, system: number): Promise<boolean> {
  return linkToFeZoneAll(anchor, [system]);
}

/**
 * Adds every one of `ids` that can be linked to the zone `anchor` anchors, in one edit; the
 * ones that cannot are left out, and only when none can is the first refusal reported.
 */
export async function linkToFeZoneAll(anchor: number, ids: number[]): Promise<boolean> {
  const a = systems().get(anchor);
  if (!a) return false;
  const linkable: number[] = [];
  let refusal: string | null = null;
  for (const id of [...new Set(ids)].sort((x, y) => x - y)) {
    const s = systems().get(id);
    if (!s) continue;
    const why = linkRefusal(a, s, systemName);
    if (why === null) linkable.push(id);
    else refusal ??= why;
  }
  if (linkable.length === 0) {
    refused(refusal);
    return false;
  }
  return setFeLinks(anchor, [...linkedIds(a), ...linkable]);
}

/** Takes `system` out of the systems linked to the zone `anchor` anchors. */
export async function unlinkFromFeZone(anchor: number, system: number): Promise<boolean> {
  const [a, s] = [systems().get(anchor), systems().get(system)];
  if (!a || !s) return false;
  const left = linkedIds(a).filter((id) => id !== system);
  return setFeLinks(anchor, left, unlinkRefusal(a, s, systemName));
}

/** Gives the zone `anchor` anchors back to the mod's own rule: no custom connections at all. */
export async function resetFeLinks(anchor: number): Promise<boolean> {
  if (!systems().has(anchor)) return false;
  return setFeLinks(anchor, []);
}

/** Takes `system` off every connection id no zone anchor takes; its links to zones stay. */
export async function dropDanglingFeLinks(system: number): Promise<boolean> {
  const s = systems().get(system);
  if (!s) return false;
  const taken = new Set(linkedAnchors(s, systems()).map((a) => a.fe_link.id));
  const to = s.fe_link.to.filter((id) => taken.has(id));
  if (to.length === s.fe_link.to.length) return true;
  return applyOp({ type: "SetFeLinkFlags", entries: [[system, { ...s.fe_link, to }]] });
}

function linkedIds(anchor: SystemNode): number[] {
  return linkedTo(anchor, systems()).map((l) => l.id);
}

/** A system's name for a refusal, as the status bar shows it. */
function systemName(s: SystemNode): string {
  return useGalaxyStore.getState().systemName(s.id);
}
