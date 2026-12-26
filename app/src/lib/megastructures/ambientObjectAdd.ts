/**
 * The Add ambient object browser: its words, the objects it lists under their headings, the
 * search over them, and what its preview says of the one picked.
 */
import type { AmbientObjectView } from "../../generated/AmbientObjectView";
import { t, type MessageKey } from "../i18n";
import { keyWords } from "../text";

export const ADD_AMBIENT_OBJECT_HERE_LABEL: MessageKey = "edits.ambient.add_here";

export const AMBIENT_OBJECTS_NEED_GAME_DATA: MessageKey = "edits.ambient.needs_game_data";

export const READING_AMBIENT_OBJECTS: MessageKey = "edits.ambient.reading";

export const NO_AMBIENT_OBJECT_TYPES: MessageKey = "edits.ambient.no_types";

export const NO_AMBIENT_OBJECT_MATCHES: MessageKey = "edits.ambient.no_matches";

/** The heading of the objects an initializer places in its systems. */
export const PLACED_IN_SYSTEMS: MessageKey = "edits.ambient.placed_in_systems";

/** The heading of every other object, mods' included. */
export const OTHER_OBJECTS: MessageKey = "edits.ambient.other_objects";

export const DELETE_AMBIENT_OBJECT: MessageKey = "edits.ambient.delete";

/** The heading `view` is listed under. */
export function ambientObjectGroup(view: AmbientObjectView): string {
  return t(view.placed_by.length > 0 ? PLACED_IN_SYSTEMS : OTHER_OBJECTS);
}

/** Every object of `views`: those an initializer places first, then the rest, each by name. */
export function ambientObjectEntries(
  views: ReadonlyMap<string, AmbientObjectView>,
): AmbientObjectView[] {
  const placedFirst = (v: AmbientObjectView) => (v.placed_by.length > 0 ? 0 : 1);
  return [...views.values()].sort(
    (a, b) =>
      placedFirst(a) - placedFirst(b) || a.name.localeCompare(b.name) || a.key.localeCompare(b.key),
  );
}

/** The entries whose name or key holds `query`, whatever its case, in their order. */
export function matchingAmbientObjects(
  entries: readonly AmbientObjectView[],
  query: string,
): readonly AmbientObjectView[] {
  const needle = query.trim().toLowerCase();
  if (needle === "") return entries;
  return entries.filter(
    (v) => v.name.toLowerCase().includes(needle) || v.key.toLowerCase().includes(needle),
  );
}

/** What the game does with `view` in a system: whether its name shows and whether it can be selected. */
export function inGameLines(view: AmbientObjectView): string[] {
  return [
    t(view.show_name ? "edits.ambient.visible_by_name" : "edits.ambient.no_name_shown"),
    t(view.selectable ? "edits.ambient.selectable" : "edits.ambient.not_selectable"),
  ];
}

/** What an object of type `kind` is called: its game data name, else its key made readable. */
export function ambientObjectName(
  kind: string,
  views: ReadonlyMap<string, AmbientObjectView> | null,
): string {
  return views?.get(kind)?.name ?? keyWords(kind);
}

/** What the browser and the page say when the ambient objects couldn't be read. */
export function ambientObjectsUnread(why: string): string {
  return t("edits.ambient.unread", { why });
}

/**
 * What tells each of `entries` apart from the others of its name, by key, beside the key itself:
 * what the game does with it where no two of the name share that, else null. An object whose name
 * no other shares has no entry.
 */
export function namesakes(
  entries: readonly AmbientObjectView[],
): ReadonlyMap<string, string | null> {
  const byName = new Map<string, AmbientObjectView[]>();
  for (const v of entries) byName.set(v.name, [...(byName.get(v.name) ?? []), v]);
  return new Map(
    [...byName.values()]
      .filter((same) => same.length > 1)
      .flatMap((same) => {
        const lines = same.map((v) => inGameLines(v).join(" · "));
        const apart = new Set(lines).size === same.length;
        return same.map((v, i) => [v.key, apart ? lines[i] : null] as const);
      }),
  );
}
