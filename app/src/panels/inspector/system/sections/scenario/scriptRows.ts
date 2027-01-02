import type { ReferenceVia } from "../../../../../generated/ReferenceVia";
import type { ScriptRow } from "../../../../../generated/ScriptRow";
import type { ScriptRowKind } from "../../../../../generated/ScriptRowKind";
import { listed, searchText } from "../../../../../lib/text";

/** The order the section lists its groups in: what runs first, then what the chain reaches. */
export const KIND_ORDER: readonly ScriptRowKind[] = [
  "initializer",
  "spawned_initializer",
  "scripted_effect",
  "scenario_effect",
  "event",
  "on_action",
];

/** The key a script writes to reach a system, without the flag or target it named. */
const VIA_KEY: Record<ReferenceVia, string> = {
  star_flag: "has_star_flag",
  global_flag: "has_global_flag",
  planet_flag: "has_planet_flag",
  event_target: "event_target",
  initializer: "initializer",
  call: "call",
};

/** What tells one row from another across renders: the triple the backend built the row on. */
export function rowKey(row: ScriptRow): string {
  const { location } = row.sites[0];
  return `${row.kind}:${row.name}:${location.file ?? location.display}`;
}

/** What a collapsed row says about its sites: the ways they name the system, and whose file won. */
export function summaryLine(row: ScriptRow): string {
  const vias = [...new Set(row.vias)].map((via) => VIA_KEY[via]);
  const { layer } = row.sites[0].location;
  return vias.length === 0 ? layer : `${listed(vias, "comma")} · ${layer}`;
}

/** The filter matches what the reader can see: the name, its localised title and the files. */
function matches(row: ScriptRow, needle: string): boolean {
  if (searchText(row.name).includes(needle)) return true;
  if (row.title !== null && searchText(row.title).includes(needle)) return true;
  return row.sites.some((site) => searchText(site.location.display).includes(needle));
}

/** The rows `query` names. */
export function matchingRows(rows: readonly ScriptRow[], query: string): readonly ScriptRow[] {
  const needle = searchText(query.trim());
  return rows.filter((row) => matches(row, needle));
}
