import { create } from "zustand";
import type { DocumentKind } from "../../generated/DocumentKind";
import type { SaveMeta } from "../../generated/SaveMeta";
import { PREF_KEYS } from "../app/prefKeys";
import { prefField } from "../app/prefs";
import { DOCUMENT_KINDS, isDocumentKind } from "../../lib/documentKinds";
import { samePath } from "../../lib/paths";

/** One document recently opened, either kind, for the Open screen and the File menu. */
export interface RecentDoc {
  kind: DocumentKind;
  path: string;
  title: string;
  openedAt: number;
  /** A save's empire, date and version; a scenario's is its system count, written when shown. */
  subtitle: string;
  /** How many systems it had when opened; an entry from before 0.31.0 may have none. */
  systems?: number;
}

/** What a recent document's row says of it. */
type RecentText = Pick<RecentDoc, "title" | "subtitle" | "systems">;

export interface RecentsState {
  recents: RecentDoc[];
  /** Records a document as just opened: dedupes by path, newest first, capped. */
  noteOpened(doc: Omit<RecentDoc, "openedAt">): void;
  /** Puts `text` on the listed document at `path`, once its file holds another version. */
  restate(path: string, text: RecentText): void;
  forget(path: string): void;
  /** Removes every listed path in one write. */
  forgetAll(paths: string[]): void;
  clear(): void;
}

const RECENTS_CAP = 10;

const RECENTS = prefField<unknown[]>(PREF_KEYS.recents, [], Array.isArray);

export function recentSubtitle(kind: DocumentKind, meta: SaveMeta | null): string {
  return DOCUMENT_KINDS[kind].recentSubtitle(meta);
}

/** What a document is listed with; `systems` is left out where they were not counted. */
export function recentText(
  kind: DocumentKind,
  title: string,
  meta: SaveMeta | null,
  systems?: number,
): RecentText {
  return { title, subtitle: recentSubtitle(kind, meta), systems };
}

function isRecentDoc(value: unknown): value is RecentDoc {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Record<string, unknown>;
  return (
    isDocumentKind(v.kind) &&
    typeof v.path === "string" &&
    typeof v.title === "string" &&
    typeof v.openedAt === "number" &&
    typeof v.subtitle === "string" &&
    (v.systems === undefined || typeof v.systems === "number")
  );
}

function loadRecents(): RecentDoc[] {
  return RECENTS.read().filter(isRecentDoc).slice(0, RECENTS_CAP);
}

export const useRecentsStore = create<RecentsState>((set, get) => ({
  recents: loadRecents(),

  noteOpened(doc) {
    const rest = get().recents.filter((r) => !samePath(r.path, doc.path));
    const recents = [{ ...doc, openedAt: Date.now() }, ...rest].slice(0, RECENTS_CAP);
    set({ recents });
    RECENTS.save(recents);
  },

  restate(path, text) {
    const recents = get().recents.map((r) => (r.path === path ? { ...r, ...text } : r));
    set({ recents });
    RECENTS.save(recents);
  },

  forget(path) {
    const recents = get().recents.filter((r) => r.path !== path);
    set({ recents });
    RECENTS.save(recents);
  },

  forgetAll(paths) {
    const gone = new Set(paths);
    const recents = get().recents.filter((r) => !gone.has(r.path));
    set({ recents });
    RECENTS.save(recents);
  },

  clear() {
    set({ recents: [] });
    RECENTS.save([]);
  },
}));
