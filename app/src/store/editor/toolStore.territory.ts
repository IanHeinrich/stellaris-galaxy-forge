import type { StoreApi } from "zustand";
import type { Renumbering } from "../../lib/renumber";
import { refusalText } from "../../lib/territoryCopy";
import {
  coloniesOf,
  followedMarks,
  markRefusal,
  NO_MARKS,
  sweptMarks,
  type Colonies,
  type MarkAction,
  type MarkRefusal,
  type Marks,
  type Recipient,
} from "../../lib/territoryMarks";
import { newOwnerRows } from "../browserRows";
import { useDetailsStore, type DetailsState } from "../detailsStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import type { ToolState } from "../toolStore";

/** The Territory tool's state: the systems marked for another owner, waiting for Confirm. */
export interface TerritoryState {
  /** Who a stroke marks systems for; null until the tool is first picked in this document. */
  territoryTo: Recipient | null;
  /** Each marked system and who it goes to. */
  marks: Marks;
  /** The stroke held on the map: what it does, once a system has decided that, and the marks before it. */
  markStroke: { action: MarkAction | null; before: Marks } | null;
  /** Whether Confirm is on its way, which holds the marks as they are. */
  givingMarks: boolean;
  /** Picks the first empire the Owner field lists, until the player picks another. */
  startTerritory(): void;
  setTerritoryTo(to: Recipient): void;
  /** A click on system `id`: marks it, or takes its mark off, or says why it can't be marked. */
  markSystem(id: number): void;
  /** Carries the held stroke on over `ids`, in the order it met them, starting it on the first call. */
  sweepMarks(ids: readonly number[]): void;
  /** Ends the held stroke; `cancelled` puts back the marks from before it. */
  endMarkStroke(cancelled: boolean): void;
  /** Takes every mark off, unless Confirm is on its way; true when there was one. */
  clearMarks(): boolean;
  /** Keeps the marks an edit or a fresh read leaves with something to do, and an empire to pick. */
  followMarks(pairs: Renumbering): void;
  /** Forgets the marks and who they were for, as another document needs. */
  resetTerritory(): void;
}

/** System `id`'s colonies as `details` last read them; undefined until they are, and after an edit there. */
export function readColonies(
  { details, stale }: Pick<DetailsState, "details" | "stale">,
  id: number,
): Colonies | undefined {
  const system = stale.has(id) ? undefined : details.get(id);
  return system && coloniesOf(system.planets);
}

/** Why system `id` can't be marked for `to` as the stores stand, or null. */
function refusalNow(id: number, to: Recipient): MarkRefusal | null {
  const owner = useGalaxyStore.getState().systems.get(id)?.owner ?? null;
  return markRefusal(owner, to, readColonies(useDetailsStore.getState(), id));
}

/** The refusal the status bar was last given, which the next click or stroke takes down. */
let said: string | null = null;

function unsay(): void {
  const session = useFileSessionStore.getState();
  if (said !== null && session.error === said) session.setError(null);
  said = null;
}

function say(refusal: MarkRefusal, id: number): void {
  const galaxy = useGalaxyStore.getState();
  const owner = galaxy.systems.get(id)?.owner ?? null;
  const empire = owner === null ? "" : galaxy.countryName(owner);
  said = refusalText(refusal, galaxy.systemName(id), empire);
  useFileSessionStore.getState().setError(said);
}

export function territorySlice(
  set: StoreApi<ToolState>["setState"],
  get: StoreApi<ToolState>["getState"],
): TerritoryState {
  return {
    territoryTo: null,
    marks: NO_MARKS,
    markStroke: null,
    givingMarks: false,

    startTerritory() {
      if (get().territoryTo === null) set({ territoryTo: newOwnerRows(null)[0]?.id ?? "unowned" });
    },

    setTerritoryTo(territoryTo) {
      set({ territoryTo });
    },

    markSystem(id) {
      const to = get().territoryTo;
      if (to === null || !useGalaxyStore.getState().systems.has(id)) return;
      const refusal = refusalNow(id, to);
      if (refusal !== null) {
        say(refusal, id);
        return;
      }
      get().sweepMarks([id]);
      get().endMarkStroke(false);
    },

    sweepMarks(ids) {
      const { territoryTo: to, givingMarks, marks: before } = get();
      if (to === null || givingMarks) return;
      unsay();
      const stroke = get().markStroke ?? { action: null, before };
      const { marks, action } = sweptMarks(
        before,
        stroke.action,
        ids,
        to,
        (id) => refusalNow(id, to) !== null,
      );
      set({ marks, markStroke: { ...stroke, action } });
    },

    endMarkStroke(cancelled) {
      const stroke = get().markStroke;
      if (stroke === null) return;
      set({ markStroke: null, ...(cancelled && { marks: stroke.before }) });
    },

    clearMarks() {
      if (get().marks.size === 0) return false;
      if (!get().givingMarks) set({ marks: NO_MARKS, markStroke: null });
      return true;
    },

    followMarks(pairs) {
      const { systems, countries } = useGalaxyStore.getState();
      const gone = (to: Recipient | null) => typeof to === "number" && !countries.has(to);
      const refused = (id: number, to: Recipient) =>
        !systems.has(id) || gone(to) || refusalNow(id, to) !== null;
      const { marks, markStroke, territoryTo } = get();
      if (gone(territoryTo)) {
        set({ territoryTo: null });
        get().startTerritory();
      }
      const kept = followedMarks(marks, pairs, refused);
      const before = markStroke && followedMarks(markStroke.before, pairs, refused);
      if (kept !== marks) set({ marks: kept });
      if (markStroke && before && before !== markStroke.before) {
        set({ markStroke: { ...markStroke, before } });
      }
      // A system can be marked before its colonies are read; only then is it known to be refused.
      for (const [id, to] of marks) {
        if (!kept.has(id) && systems.has(id) && refusalNow(id, to) === "colony") say("colony", id);
      }
    },

    resetTerritory() {
      set({ territoryTo: null, marks: NO_MARKS, markStroke: null, givingMarks: false });
    },
  };
}
